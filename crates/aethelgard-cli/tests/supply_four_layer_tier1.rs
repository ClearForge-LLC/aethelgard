//! `AET-WO-1303b`: `extract`'s supply gate on s024l, the power fixture at
//! Sentinel-03's four layers and stackup, through the CLI. Split from
//! `supply_tier1` (`AET-WO-4415c` c1, ruled 2026-11-30T02:17Z) so each board
//! family is its own block in the tools shards (FEEDBACK F14); the tests are
//! unchanged.

#![allow(clippy::unwrap_used)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{Value, json};

use common::supply::{emitted, extract, gated, part, pins, s03, unsplit, write};

/// s024l: the power fixture (as the CLI tests take it) at Sentinel-03's
/// four layers and stackup, JLCPCB's tolerances included, as the measured
/// stop built it (`spike/1303b/build-fixtures.py`, at `81a8e619`); ruling 6976355662 (A)
/// gates the priced four-layer drop on it.
fn s024l() -> Value {
    let mut v = common::power::power_tree();
    let s3 = s03();
    for k in ["copper_layers", "layers", "stackup"] {
        v["board"][k] = s3["board"][k].clone();
    }
    v
}

/// s024l's board, emitted once.
fn s024l_board() -> &'static Path {
    static BOARD: OnceLock<PathBuf> = OnceLock::new();
    BOARD.get_or_init(|| emitted("s024l", &write("s024l-spec", &s024l())))
}

/// s024l's board gated at 165 mV with no fan-out cap, extracted once: the
/// four-layer test's verdict and the fan-out test's uncapped twin.
fn s024l_gated() -> &'static (i32, Value) {
    static GATED: OnceLock<(i32, Value)> = OnceLock::new();
    GATED.get_or_init(|| extract(s024l_board(), &write("s024l-pass", &gated(s024l(), 165))))
}

/// The four-layer board: every MCU supply and return pin bounded, from the
/// buck's inductor pad and to its PGND pin, every tolerance priced, and the
/// drop within 165 mV.
#[test]
fn the_four_layer_board_bounds_every_supply_pin_within_its_limit() {
    let (code, v) = s024l_gated().clone();
    // `AET-WO-4310` (3), ruled D5: the other domains' currents in the ground
    // copper are charged too, and they take the fixture past its 165 mV
    // (its 5 V load enters off the board, so it is charged at the MCU's own
    // largest return bound): the gate fails, by `supply_drop_over_limit`.
    // Its own drop, every pin bounded, is still within the limit.
    assert_ne!(code, 0, "{v}");
    assert_eq!(v["verdict"], "fail", "{v}");
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["kind"] == "supply_drop_over_limit"),
        "{v}"
    );
    // The limit declared, the part is judged by its domains (`AET-WO-1609`).
    assert_eq!(
        part(&v, "extract.supply"),
        &json!({"gate": "extract.supply", "judged": 1})
    );
    let s = &v["supplies"][0];
    assert_eq!(s["domain"], "VDD_3V3");
    assert_eq!(s["source"], json!({"reference": "L2", "pad": "2"}));
    assert_eq!(s["return"], json!({"reference": "U11", "pad": "1"}));
    // the MCU's 658 mA from its part row, the 1.8 V LDO's input and the
    // fixture's other sinks, each cited, derived or declared (the removed
    // crossing's U13 and R40 no longer among them, `AET-WO-1209` D4)
    assert_eq!(s["load_milliamps"], 714);
    let (vdd, vss) = (pins(s, "pins"), pins(s, "returns"));
    assert_eq!((vdd.len(), vss.len()), (16, 11), "{s}");
    for p in vdd.iter().chain(&vss) {
        let r = p["r_bound_microohms"]
            .as_u64()
            .unwrap_or_else(|| panic!("{p}"));
        assert!((10_000..80_000).contains(&r), "{p}");
    }
    let worst = |v: &[Value]| {
        v.iter()
            .map(|p| p["r_bound_microohms"].as_u64().unwrap())
            .max()
            .unwrap()
    };
    let drop = s["drop_bound_microvolts"].as_u64().unwrap();
    let charged: u64 = s["others"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["charge_microvolts"].as_u64().unwrap())
        .sum();
    let own = ((worst(&vdd) + worst(&vss)) * 714).div_ceil(1000);
    assert_eq!(drop, own + charged);
    assert!(own <= 165_000 && drop > 165_000, "{own} + {charged}");
    let conditions: Vec<&str> = s["conditions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    // each fabricator's tolerance priced, from its declared source, and the
    // pads' drawn size named: Sentinel-03's stackup, OSH Park's since
    // `AET-WO-4300k` (b), its track-width tolerance a declared condition
    for named in [
        "+-0.051 mm per axis of its pad (OSH Park",
        "from 0.064 mm under to 0.064 mm over its drawn size (OSH Park",
        "every track at 0.8 of its drawn width (a declared condition: OSH Park publishes no track-width tolerance",
        "pads and via pads at their drawn size",
        // an unsplit board's text, unchanged by `AET-WO-4415` h1
        "plane fill at least the outline less",
    ] {
        assert!(
            conditions.iter().any(|c| c.contains(named)),
            "{named}: {conditions:?}"
        );
    }
    assert!(
        conditions
            .iter()
            .any(|c| c.contains("every other current in the ground copper")
                && c.contains("the maximum principle, AET-WO-4310 (3)")),
        "{conditions:?}"
    );
}

/// The same board against a limit its bound exceeds: a finding, and the
/// note that the pitch set the margin.
#[test]
fn a_drop_over_its_limit_fails_with_the_pitch_note() {
    let (code, v) = extract(s024l_board(), &write("s024l-fail", &gated(s024l(), 60)));
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["verdict"], "fail", "{v}");
    let s = &v["supplies"][0];
    assert_eq!(s["verdict"], "fail");
    assert!(s["note"].as_str().unwrap().contains("pitch"), "{s}");
    let kinds: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["supply_drop_over_limit"], "{v}");
}

/// `AET-WO-4415a` (L-V1, ruled 2026-11-29T05:42Z): a domain's
/// `fanout_max_um`. Every pin the gate reads for the domain (the load's on
/// the domain and on `GND`, the regulator's source and return pads) is
/// measured on the drawn copper to its plane. A 1 µm cap names each one with
/// its length. A cap at the longest exit meets it and moves nothing in the
/// verdict but the specification's hash, and a cap 1 µm under names only
/// the pins over it.
#[test]
fn a_fanout_cap_names_each_pin_over_it_and_one_met_moves_nothing() {
    let capped = |um: u64| {
        let mut v = gated(s024l(), 165);
        let d = v["voltage_domains"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|d| d["id"] == "VDD_3V3")
            .unwrap();
        d["fanout_max_um"] = json!(um);
        extract(s024l_board(), &write(&format!("s024l-fanout-{um}"), &v))
    };
    let lengths = |v: &Value| -> Vec<(String, f64)> {
        assert_eq!(v["error"]["kind"], "FanoutUnmet", "{v}");
        let m = v["error"]["message"].as_str().unwrap();
        m.split(": ")
            .nth(1)
            .unwrap()
            .split("; ")
            .map(|e| {
                let (pin, rest) = e
                    .split_once(" exits to its ")
                    .unwrap_or_else(|| panic!("{e}"));
                let mm = rest
                    .rsplit(" over ")
                    .next()
                    .unwrap()
                    .trim_end_matches(" mm");
                (pin.to_owned(), mm.parse::<f64>().unwrap())
            })
            .collect()
    };
    let (code, v) = capped(1);
    assert_ne!(code, 0, "{v}");
    let all = lengths(&v);
    // every pin the gate reads: the load's on both nets and both terminals
    let pins: Vec<&str> = all.iter().map(|(p, _)| p.as_str()).collect();
    assert!(
        pins.contains(&"L2.2") && pins.contains(&"U11.1"),
        "{pins:?}"
    );
    assert!(
        pins.iter().filter(|p| p.starts_with("U1.")).count() >= 2,
        "{pins:?}"
    );
    let longest_nm = all
        .iter()
        .map(|(_, mm)| (mm * 1e6).round() as u64)
        .max()
        .unwrap();
    let cap_um = longest_nm.div_ceil(1000);
    // met: the verdict is the uncapped one, its hash aside
    let (code_met, mut met) = capped(cap_um);
    let (code_un, mut un) = s024l_gated().clone();
    assert_eq!(code_met, code_un, "{met}");
    for v in [&mut met, &mut un] {
        v.as_object_mut().unwrap().remove("specification_sha256");
    }
    assert_eq!(met, un);
    // 1 µm under: exactly the pins over it
    let (code, v) = capped(cap_um - 1);
    assert_ne!(code, 0, "{v}");
    let over: Vec<String> = all
        .iter()
        .filter(|(_, mm)| (mm * 1e6).round() as u64 > (cap_um - 1) * 1000)
        .map(|(p, _)| p.clone())
        .collect();
    assert!(!over.is_empty());
    assert_eq!(
        lengths(&v).into_iter().map(|(p, _)| p).collect::<Vec<_>>(),
        over
    );
}

/// `AET-WO-1920` O3 (ruled 2026-12-01T04:29Z): every limit's checks run
/// before any limit's copper gate, so a specification with two defects is
/// refused by the later limit's check. Here `VDD_3V3` carries a 1 µm fan-out
/// cap (`FanoutUnmet`, judged on its drawn copper) and a second limit names
/// `VDD_5V`, which the MCU has no pin on (`SupplyTerminalMissing`). Before
/// the pre-pass the first limit's `FanoutUnmet` was named; now the second's
/// `SupplyTerminalMissing` is. Each defect alone is refused as before.
#[test]
fn a_later_limits_terminal_refusal_is_named_before_an_earlier_limits_copper() {
    let cap = |v: &mut Value| {
        let d = v["voltage_domains"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|d| d["id"] == "VDD_3V3")
            .unwrap();
        d["fanout_max_um"] = json!(1);
    };
    let five = |v: &mut Value| {
        v["power"]["drop_limits"]
            .as_array_mut()
            .unwrap()
            .push(json!({"domain": "VDD_5V", "max_millivolts": 250, "source": "test: the limit"}));
    };
    let kind = |label: &str, edits: &[&dyn Fn(&mut Value)]| {
        let mut v = gated(s024l(), 165);
        for e in edits {
            e(&mut v);
        }
        let (code, r) = extract(s024l_board(), &write(label, &v));
        assert_ne!(code, 0, "{r}");
        r["error"]["kind"].as_str().unwrap().to_owned()
    };
    assert_eq!(kind("s024l-cap-only", &[&cap]), "FanoutUnmet");
    assert_eq!(kind("s024l-five-only", &[&five]), "SupplyTerminalMissing");
    assert_eq!(
        kind("s024l-cap-five", &[&cap, &five]),
        "SupplyTerminalMissing"
    );
}

/// The power ground's specification: s024l gated at 165 mV, the block with
/// the input, U10 (a buck) and U12 its members and R70 its tie, and J9 a
/// 1.8 V port grounded on the power ground alone, its mounting pads with it
/// (F24), so R70 is the one join; with `j9_on_gnd`, J9's pin 2 on `GND` as
/// well, so J9 is a second join (F20). `AET-WO-4415` h2 (PREDICTIONS-h2
/// §1): `VDD_5V`'s 2,000 mA port budget is J10's, a member 5 V port
/// grounded on the power ground, so it never crosses the tie (356 mA does),
/// and U10's loss is trimmed to 1,100 mW (FEEDBACK F39, ruled (A) at
/// 14:46Z): with J9, J10 and J11 in the row under the core the strip is short,
/// and U10 keeps 1,124 mm² of F.Cu against the 1,500 its 1,170 mW needs
/// (`BuckPourShort`), where 1,100 mW needs 1,000. Sentinel-03 holds
/// untrimmed.
fn s024l_split(j9_on_gnd: bool) -> Value {
    let mut v = gated(s024l(), 165);
    v["power"]["ground_split"] = json!({
        "net": "GND_PWR",
        "members": {"input": true, "regulators": ["U10", "U12"]},
        "tie": {"reference": "R70", "part": "CRCW0402_Z_0"},
        "source": "AET-WO-4415 h2: the input and two members, U10 a buck"
    });
    assert_eq!(v["power"]["loads"][0]["domain"], "VDD_5V");
    v["power"]["loads"][0]["reference"] = json!("J10");
    let nets = [
        Some("VDD_1V8"),
        j9_on_gnd.then_some("GND"),
        None,
        Some("GND_PWR"),
    ];
    let pins: Vec<Value> = (0..4)
        .map(|i| json!({"pin": (i + 1).to_string(), "net": nets[i], "offboard": null}))
        .collect();
    let five = ["VDD_5V", "", "", "GND_PWR"].map(|n| (!n.is_empty()).then_some(n));
    let five: Vec<Value> = (0..4)
        .map(|i| json!({"pin": (i + 1).to_string(), "net": five[i], "offboard": null}))
        .collect();
    let connectors = v["connectors"].as_array_mut().unwrap();
    connectors
        .push(json!({"reference": "J9", "part": "SM04B-GHS-TB", "standard": null, "pins": pins}));
    // J11, a second member 5 V port, carries no load of its own: with J9 and
    // J10 it runs the port row past the strip, so the region `emit` draws is
    // a union of two rectangles (h2b)
    for reference in ["J10", "J11"] {
        connectors.push(
            json!({"reference": reference, "part": "SM04B-GHS-TB", "standard": null, "pins": five}),
        );
    }
    // `AET-WO-4415` h1: a test point on the power ground, which `check
    // support` holds to its rail (F34)
    v["test_points"] = json!([{"net": "GND_PWR", "reference": "TP9"}]);
    // (A), ruled 2026-12-08T14:46Z: the ports in the row leave the strip
    // short; Sentinel-03 holds untrimmed (spike/4415/4415h/BOUNDS-S03.md)
    v["power"]["regulators"][0]["junction"]["loss_milliwatts"] = json!({
        "value": 1100,
        "source": "AET-WO-4415 h2b: a planted loss, so U10's need is the 10 cm2 point on the strip the port row leaves short"
    });
    v
}

/// `AET-WO-4415` g2, placed by h2's strip and port row: the members as
/// DESIGN §1.1 declares them on Sentinel-03, the input and U10, drawn on the
/// power ground's rail and placed inside its 100 x 100 mm bound, its 5 V
/// ports in a row on the bottom edge under the core (h2b), no routing
/// ([`aethelgard_eda::schematic::placement`]):
/// J4's minus pin, its hot-plug bulk C1, its protection's gate resistor R60
/// and U10's every ground pin, with R70 the tie, and U11 and U13, no
/// members, on `GND`. The 5 V ports name the power ground on their ground
/// pins (or 2,000 mA more crosses R70), so a connector pin draws it as the
/// rail.
#[test]
fn the_members_ground_on_the_power_ground_and_the_tie_joins_it_to_gnd() {
    use aethelgard_eda::schematic::placement;
    let solve = |v: Value| {
        let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
        let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
        let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
        (spec, solved, table)
    };
    let read = |spec: &aethelgard_ir::Specification, text: &str| {
        let tree = aethelgard_eda::strict::board(text).unwrap();
        let stack = aethelgard_eda::stack::Stack::of(spec).unwrap();
        aethelgard_eda::route::read(&tree, &stack).unwrap().0
    };
    // the unsplit board's (`AET-WO-4423` A1): the adopted one carries its own
    let mut v = unsplit();
    v["power"]["ground_split"] = json!({
        "net": "GND_PWR",
        "members": {"input": true, "regulators": ["U10"]},
        "tie": {"reference": "R70", "part": "CRCW0402_Z_0"},
        "source": "AET-WO-4415 g2: the members planted"
    });
    for c in v["connectors"].as_array_mut().unwrap() {
        if ["J6", "J7", "J8"].contains(&c["reference"].as_str().unwrap()) {
            for p in c["pins"].as_array_mut().unwrap() {
                if p["net"] == "GND" {
                    p["net"] = json!("GND_PWR");
                }
            }
        }
    }
    // the row refuses by name when it cannot clear (the 14:46Z ruling): at
    // 100 x 97 mm, under the best height the row reaches (97.15 mm), the
    // width fits and `OutlineUnreachable` names the height over
    let mut tight = v.clone();
    tight["board"]["max_outline_um"]["height"] = json!(97_000);
    let (t, t_solved, t_table) = solve(tight);
    let e = placement(&t, &t_solved, &t_table).unwrap_err();
    assert_eq!(e.kind(), "OutlineUnreachable", "{e}");
    assert!(e.to_string().contains("over by 0.000 x 0.150 mm"), "{e}");
    let (spec, solved, table) = solve(v);
    let plain = {
        let mut p = spec.clone();
        p.power.as_mut().unwrap().ground_split = None;
        p
    };
    let text = placement(&spec, &solved, &table).unwrap_or_else(|e| panic!("{}: {e}", e.kind()));
    // a placed board carries no zone, so its pads are read without the split
    let b = read(&plain, &text);
    let nets = |reference: &str| -> Vec<&str> {
        let p = b.parts.iter().find(|p| p.reference == reference).unwrap();
        let mut n: Vec<&str> = p.pads.iter().filter_map(|p| p.net.as_deref()).collect();
        n.sort_unstable();
        n.dedup();
        n
    };
    for (reference, on, off) in [
        ("J4", "GND_PWR", "GND"),
        ("C1", "GND_PWR", "GND"),
        ("R60", "GND_PWR", "GND"),
        ("U10", "GND_PWR", "GND"),
        ("U11", "GND", "GND_PWR"),
        ("U13", "GND", "GND_PWR"),
    ] {
        let n = nets(reference);
        assert!(n.contains(&on) && !n.contains(&off), "{reference}: {n:?}");
    }
    assert_eq!(nets("R70"), ["GND", "GND_PWR"]);
    assert!(nets("J6").contains(&"GND_PWR"), "{:?}", nets("J6"));
    turned_to_the_input(&b, "J4", &text);
    // every port on the power ground (J4, the input, aside) in the row
    let ports: Vec<_> = b
        .parts
        .iter()
        .filter(|p| p.reference.starts_with('J') && p.reference != "J4")
        .filter(|p| p.pads.iter().any(|q| q.net.as_deref() == Some("GND_PWR")))
        .collect();
    assert!(ports.len() >= 3, "{}", ports.len());
    for p in ports {
        let bottom = p
            .courtyard
            .iter()
            .map(|&(a, z)| a.1.max(z.1))
            .max()
            .unwrap();
        assert!(
            b.outline.y1 - bottom <= 500_000,
            "{} off the bottom edge",
            p.reference
        );
    }
}

/// `AET-WO-4415` h2a: a power ground's block turned on the grid, its input's
/// bulk C1 between the input's connector `input` and U10, top to bottom on
/// the strip ([`aethelgard_eda::pcb`]'s `power_strip`), and the origin of
/// every footprint with a pad on the power ground on the placer's 50 um grid
/// in `text`.
/// Every connector is on the board's edge, too ([`on_an_edge`]).
fn turned_to_the_input(b: &aethelgard_eda::route::Board, input: &str, text: &str) {
    let y = |reference: &str| {
        let p = b.parts.iter().find(|p| p.reference == reference).unwrap();
        let n = i64::try_from(p.pads.len()).unwrap();
        p.pads.iter().map(|q| q.rect.y0 + q.rect.y1).sum::<i64>() / (2 * n)
    };
    let order = [y(input), y("C1"), y("U10")];
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "{input}, C1, U10 at {order:?}"
    );
    let member = |reference: &str| {
        b.parts.iter().any(|p| {
            p.reference == reference && p.pads.iter().any(|q| q.net.as_deref() == Some("GND_PWR"))
        })
    };
    let on = |v: &str| (v.parse::<f64>().unwrap() * 1000.0).round() as i64 % 50 == 0;
    let mut members = 0;
    for f in text.split("\n\t(footprint ").skip(1) {
        let reference = f.split("(property \"Reference\" \"").nth(1).unwrap();
        let reference = &reference[..reference.find('"').unwrap()];
        let at = f.lines().find(|l| l.starts_with("\t\t(at ")).unwrap();
        if member(reference) {
            members += 1;
            let xy: Vec<&str> = at[6..].trim_end_matches(')').split(' ').take(2).collect();
            assert!(xy.iter().all(|v| on(v)), "{reference} {at}");
        }
    }
    assert!(members > 3, "{members}");
    for p in b.parts.iter().filter(|p| p.reference.starts_with('J')) {
        assert!(on_an_edge(b, &p.reference), "{} off the edge", p.reference);
    }
}

/// Whether `reference`'s courtyard meets the board's edge, as the placer
/// sets a connector there: its cable side within 0.5 mm inside it (a column
/// takes its edge from its deepest connector; a part inside the board is
/// at least `IC_GAP_NM`, 1 mm, from it).
fn on_an_edge(b: &aethelgard_eda::route::Board, reference: &str) -> bool {
    let p = b.parts.iter().find(|p| p.reference == reference).unwrap();
    let pts: Vec<(i64, i64)> = p.courtyard.iter().flat_map(|&(a, z)| [a, z]).collect();
    let (o, near) = (b.outline, |a: i64, e: i64| (a - e).abs() <= 500_000);
    pts.iter().any(|&(x, _)| near(x, o.x0) || near(x, o.x1))
        || pts.iter().any(|&(_, y)| near(y, o.y0) || near(y, o.y1))
}

/// [`s024l_split`] emitted through the public entry
/// ([`aethelgard_eda::schematic::emit`]), the power ground's region the
/// placer's (`AET-WO-4415` h2), no refusal bypassed, with its
/// specification's path and its solved topology.
fn split_emitted(
    j9_on_gnd: bool,
) -> (
    aethelgard_eda::schematic::Emission,
    PathBuf,
    aethelgard_ir::Specification,
    aethelgard_ir::SolvedTopology,
) {
    let v = s024l_split(j9_on_gnd);
    let path = write(&format!("s024l-split-{j9_on_gnd}"), &v);
    let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let e = aethelgard_eda::schematic::emit(&spec, &solved, &table)
        .unwrap_or_else(|e| panic!("{}: {e}", e.kind()));
    (e, path, spec, solved)
}

/// The supply gate's split and its charge for `VDD_1V8`'s load, which J9
/// grounds on the power ground: `(ground_split, charge, condition)`, the
/// condition `None` when the joins earn it no credit.
fn split_charged(board: &Path, spec: &Path) -> (Value, Value, Option<String>) {
    let (code, v) = extract(board, spec);
    assert_ne!(code, 2, "{v}");
    let s = &v["supplies"][0];
    assert_eq!(s["domain"], "VDD_3V3", "{v}");
    let low = s["others"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["what"].as_str().unwrap().starts_with("`VDD_1V8`'s load"))
        .unwrap_or_else(|| panic!("{s}"));
    (
        s["ground_split"].clone(),
        low["charge_microvolts"].clone(),
        low["condition"].as_str().map(str::to_owned),
    )
}

/// `AET-WO-4415` g2 (F26; the 08:51Z ruling's point 1 and the 15:41Z
/// ruling), placed by h2: the split path in `supplies()`, end to end, on the
/// board public `emit` draws ([`split_emitted`]), a single tie:
/// `tests/fixtures/s024l-split.kicad_pcb`, held to the emitter's bytes.
/// The members, the input, U10 and U12, ground on the rail `GND_PWR`, R70
/// ties it to `GND`, and J9 grounds `VDD_1V8` on it alone, its mounting
/// pads with it. The region is the placer's strip on the west edge and its
/// port row under the core (h2b), a union of two rectangles, read back
/// from each zone as its strips; U10's junction screen passes on the
/// strip's copper at the trimmed 1,100 mW ([`s024l_split`]). The rail is
/// drawn with `GND`'s symbol. ERC, DRC and parity pass, and `K5` reads U12's return on the power ground. The gate
/// counts one join on the read copper, R70, writes the split, and charges
/// `VDD_1V8`'s load, which never crosses the tie, 0 under the named
/// condition.
#[test]
fn a_placed_power_ground_is_read_from_the_copper_and_written() {
    let (e, path, spec, solved) = split_emitted(false);
    let board = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/s024l-split.kicad_pcb");
    if std::env::var_os("AETHELGARD_BLESS").is_some() {
        std::fs::write(&board, &e.board).unwrap();
    }
    assert!(
        e.board == std::fs::read_to_string(&board).unwrap(),
        "the emitter no longer draws {}: `AETHELGARD_BLESS=1 cargo test -p aethelgard-cli --test supply_four_layer_tier1 a_placed_power_ground` rewrites it",
        board.display()
    );
    // the power ground's rail is drawn with `GND`'s symbol
    let symbols: Vec<&str> = e.schematic.split("\n\t(symbol\n").skip(1).collect();
    assert!(
        symbols.iter().any(|b| b.contains("(lib_id \"power:GND\")")
            && b.contains("(property \"Value\" \"GND_PWR\"")),
        "no `power:GND` symbol valued `GND_PWR`"
    );
    // ERC, then DRC and parity, on the emitted pair
    let dir = common::supply::scratch("s024l-split-pair");
    let (pcb, sch) = (dir.join("s024l.kicad_pcb"), dir.join("s024l.kicad_sch"));
    std::fs::write(&pcb, &e.board).unwrap();
    std::fs::write(&sch, &e.schematic).unwrap();
    let (code, out) = common::supply::run(&["check", "erc", "--schematic", sch.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}");
    let (code, out) = common::supply::run(&[
        "check",
        "drc",
        "--board",
        pcb.to_str().unwrap(),
        "--spec",
        path.to_str().unwrap(),
        "--schematic",
        sch.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{out}");
    // `check support` holds TP9 to the power ground's rail (h1, F34): it is
    // not off its net, whatever else this fixture lacks (before h1 it was
    // held to the label `/GND_PWR`). J9's pin 4 is judged now too, and is on
    // its net; before h1 it was not judged, which no finding tells apart.
    let (_, out) = common::supply::run(&[
        "check",
        "support",
        "--schematic",
        sch.to_str().unwrap(),
        "--board",
        pcb.to_str().unwrap(),
        "--spec",
        path.to_str().unwrap(),
    ]);
    let findings = out["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("{out}"));
    assert!(
        !findings.iter().any(|f| {
            let m = f["message"].as_str().unwrap_or("");
            m.contains("TP9") || m.contains("J9 pin")
        }),
        "{out}"
    );
    // K5: U12, a member, returns on the power ground; with no block, on `GND`
    let tree = aethelgard_eda::strict::board(&e.board).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let (b, routed) = aethelgard_eda::route::read(&tree, &stack).unwrap();
    // the outer pours are split as the plane is (h1): the power ground's
    // over its region, `GND`'s over the rest, each read from its zone
    for layer in ["F.Cu", "In1.Cu", "B.Cu"] {
        for net in ["GND", "GND_PWR"] {
            let z = routed
                .zones
                .iter()
                .find(|z| z.net == net && z.layer == layer)
                .unwrap_or_else(|| panic!("no {net} zone on {layer}"));
            assert_eq!(
                z.region,
                b.stack.region(net, layer, b.outline),
                "{net} {layer}"
            );
        }
    }
    assert!(b.stack.is_pour("GND_PWR", "F.Cu") && b.stack.is_pour("GND_PWR", "B.Cu"));
    turned_to_the_input(&b, "J1", &e.board);
    // h2: the placer's region, the strip on the west edge and the port row
    // along the bottom one, read back as the union's two strips: the strip
    // from the top down to the row, then the row's band, wider
    let own = b.stack.region("GND_PWR", "In1.Cu", b.outline);
    let [strip, row] = own.as_slice() else {
        panic!("{own:?}")
    };
    assert_eq!(
        (strip.x0, strip.y0, row.x0, row.y1),
        (b.outline.x0, b.outline.y0, b.outline.x0, b.outline.y1)
    );
    assert!(row.x1 > strip.x1 && strip.y1 == row.y0, "{own:?}");
    for port in ["J9", "J10", "J11"] {
        let p = b.parts.iter().find(|p| p.reference == port).unwrap();
        assert!(p.pads.iter().all(|q| row.contains(q.rect)), "{p:?}");
    }
    aethelgard_eda::loops::source_pads(&b, &solved, &spec).unwrap();
    let mut plain = spec.clone();
    plain.power.as_mut().unwrap().ground_split = None;
    let k5 = aethelgard_eda::loops::source_pads(&b, &solved, &plain).unwrap_err();
    assert!(
        k5.contains("`VDD_1V8`'s return pad") && k5.contains("`GND_PWR`, not `GND`"),
        "{k5}"
    );
    let (split, charge, condition) = split_charged(&board, &path);
    assert_eq!(
        split,
        json!({"net": "GND_PWR", "joins": 1, "parts": ["R70"]})
    );
    assert_eq!(charge, 0);
    // the note's split text (h1): a plane's fill is its zone's region
    let (_, v) = extract(&board, &path);
    // U10's junction screen, a member buck on the strip's copper, trimmed
    // (1,100 mW: 1,000 mm² a layer)
    let u10 = v["thermal"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["reference"] == "U10")
        .unwrap_or_else(|| panic!("{v}"));
    assert_eq!(u10["verdict"], "pass", "{u10}");
    for layer in ["F.Cu", "In1.Cu", "B.Cu"] {
        assert!(
            u10["joined_square_millimetres"][layer].as_u64().unwrap() >= 1000,
            "{u10}"
        );
    }
    let conditions = v["supplies"][0]["conditions"].to_string();
    assert!(
        conditions.contains("plane fill at least each plane's zone's region as read (the outline, or a split ground's region) less"),
        "{conditions}"
    );
    assert!(
        condition
            .is_some_and(|c| c.contains("it enters on `GND_PWR`, which joins GND at R70 alone")),
        "{v}"
    );
}

/// The conservative path (the 15:41Z ruling): J9 left on both nets, its pin 2
/// on `GND` and its mounting pads with it, as before g2, is a second join
/// (F20), so `VDD_1V8`'s load loses its single-join credit and is charged.
/// On h2a's board J9, no member, is on the east edge, far from R70: its
/// two joins' bound exceeds the load's own return bound, so it takes no
/// credit and is charged at that bound, with no condition (the gate's case
/// 11; before h2a, J9 by the region, it took the credit under the condition
/// naming both).
#[test]
fn a_port_on_both_grounds_is_a_second_join_and_its_load_is_charged() {
    let (e, path, spec, _) = split_emitted(true);
    // its mounting pads stay on `GND`, as a port's on both nets did before g2
    let tree = aethelgard_eda::strict::board(&e.board).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let (b, _) = aethelgard_eda::route::read(&tree, &stack).unwrap();
    let j9 = b.parts.iter().find(|p| p.reference == "J9").unwrap();
    let mounts: Vec<_> = j9.pads.iter().filter(|p| p.number == "MP").collect();
    assert!(!mounts.is_empty(), "{j9:?}");
    assert!(
        mounts.iter().all(|p| p.net.as_deref() == Some("GND")),
        "{mounts:?}"
    );
    let board = common::supply::scratch("s024l-split-two").join("s024l.kicad_pcb");
    std::fs::write(&board, &e.board).unwrap();
    let (split, charge, condition) = split_charged(&board, &path);
    assert_eq!(
        split,
        json!({"net": "GND_PWR", "joins": 2, "parts": ["J9", "R70"]})
    );
    assert!(charge.as_u64().unwrap() > 0, "{charge}");
    assert_eq!(condition, None);
    // no member and no tie: a connector, on the board's edge
    assert!(on_an_edge(&b, "J9"));
}

/// `AET-WO-4415` h1 (F34): what a declared power ground makes undrawable is
/// refused by name before anything is placed. The input's hot-plug bulk,
/// whose minus is on the power ground when the input is a member, would be
/// anchored to the first battery-fed regulator, U10, on `GND`, across the
/// tie: `GroundSplitHotPlugAcross`. (U10 no member, the plant grounds J10
/// and J11, its 5 V ports, on `GND` and trims `VDD_5V`'s 2,000 mA port budget to
/// 1,000 mA, so the tie's rating, 1,661 mA crossing it untrimmed, lets
/// `validate` pass and the anchor is reached.) A regulator's
/// control wired to the power ground is a strap to a rail, refused by
/// `validate` as one to `GND` is.
#[test]
fn a_hot_plug_bulk_across_the_tie_and_a_control_on_the_power_ground_are_refused() {
    let mut v = s024l_split(false);
    v["power"]["ground_split"]["members"] = json!({"input": true, "regulators": ["U12"]});
    v["power"]["loads"][0]["milliamps"] = json!(1000);
    for port in v["connectors"].as_array_mut().unwrap() {
        if port["reference"] == "J10" || port["reference"] == "J11" {
            port["pins"][3]["net"] = json!("GND");
        }
    }
    let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let e = aethelgard_eda::schematic::placement(&spec, &solved, &table).unwrap_err();
    assert_eq!(
        (e.kind(), e.id()),
        ("GroundSplitHotPlugAcross", Some("power.ground_split"))
    );
    assert!(
        e.to_string()
            .contains("`J1`'s hot-plug bulk returns on `GND_PWR`")
            && e.to_string().contains("anchored to U10's ground pin"),
        "{e}"
    );
    let mut v = s024l_split(false);
    v["power"]["regulators"][0]["controls"][1] =
        json!({"pin": "PG", "strap": null, "wire": {"net": "GND_PWR", "role": "h1"}});
    let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let e = spec.validate().unwrap_err();
    assert_eq!(e.kind(), "ControlPinUnwired");
    assert!(
        e.to_string()
            .contains("PG is wired to `GND_PWR`, a rail: a tie to a rail is a strap"),
        "{e}"
    );
}

/// `AET-WO-4415` h1, the work order's planted cases on the committed fixture
/// (`tests/fixtures/s024l-split.kicad_pcb`, a single tie):
/// - **the tie removed**, at both layers (the 19:51Z ruling): from the board
///   text, R70's footprint gone leaves its tracks joined to nothing, which
///   `connectivity` refuses first (`NetLabelsDisagree`); from the read
///   board, the gate counts no join and refuses `GroundSplitUnjoined`;
/// - **a member left on `GND`**: U12's one ground pin on `GND` puts U12 on
///   `GND` alone, so it is no join and R70 stays the only one, and
///   `VDD_1V8`'s load, entering on the power ground at J9, leaves at U12 on
///   `GND`: it crosses at R70 and is charged, where the fixture as drawn
///   charges it 0;
/// - **a member buck split across the nets** (h2, the 21:46Z ruling): U10's
///   exposed pad on `GND` and its PGND on the power ground make U10 a
///   second join, so `VDD_5V`'s load, entering at J10 and leaving at U10's
///   PGND, both on the power ground, loses its single-join credit (0 as
///   drawn) and is charged; the planted pad has no `GND` copper, so the
///   gate names it unread and charges the load's own worst return.
#[test]
fn a_member_left_on_gnd_and_the_tie_removed_are_charged_or_refused_by_name() {
    let v = s024l_split(false);
    let path = write("s024l-split-cases", &v);
    let spec: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let board = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/s024l-split.kicad_pcb");
    let text = std::fs::read_to_string(&board).unwrap();
    // the tie removed from the text
    let at = text.find("(property \"Reference\" \"R70\"").unwrap();
    let start = text[..at].rfind("\n\t(footprint").unwrap() + 1;
    let mut depth = 0;
    let end = start
        + text[start..]
            .char_indices()
            .find(|&(_, c)| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                c == ')' && depth == 0
            })
            .unwrap()
            .0
        + 1;
    let cut = common::supply::scratch("s024l-split-no-tie").join("s024l.kicad_pcb");
    std::fs::write(&cut, format!("{}{}", &text[..start], &text[end..])).unwrap();
    let (code, out) = extract(&cut, &path);
    assert_eq!(code, 3, "{out}");
    assert_eq!(out["error"]["kind"], "NetLabelsDisagree", "{out}");
    // the tie removed from the read board
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let read = aethelgard_eda::extract::read(&text, &stack).unwrap();
    let mut no_tie = read.clone();
    no_tie.board.parts.retain(|p| p.reference != "R70");
    let e = aethelgard_eda::supply::supplies(&spec, &solved, &table, &no_tie).unwrap_err();
    assert_eq!(e.kind, "GroundSplitUnjoined", "{}", e.message);
    // a member's ground pad left on `GND`
    let mut left = read.clone();
    let u12 = left
        .board
        .parts
        .iter_mut()
        .find(|p| p.reference == "U12")
        .unwrap();
    for pad in u12
        .pads
        .iter_mut()
        .filter(|p| p.net.as_deref() == Some("GND_PWR"))
    {
        pad.net = Some("GND".into());
    }
    let gates = aethelgard_eda::supply::supplies(&spec, &solved, &table, &left).unwrap();
    let g = gates.iter().find(|g| g.domain == "VDD_3V3").unwrap();
    let split = g.split.as_ref().unwrap();
    assert_eq!(
        (split.joins, split.parts.as_slice()),
        (1, &["R70".to_owned()][..])
    );
    let low = g
        .others
        .iter()
        .find(|o| o.what.starts_with("`VDD_1V8`'s load"))
        .unwrap();
    assert!(low.charge_microvolts.is_some_and(|c| c > 0), "{low:?}");
    assert!(
        low.condition
            .as_deref()
            .is_some_and(|c| c.contains("joins GND at R70 alone")),
        "{low:?}"
    );
    // a member buck's exposed pad on `GND`, its PGND on the power ground
    let mut across = read;
    let u10 = across
        .board
        .parts
        .iter_mut()
        .find(|p| p.reference == "U10")
        .unwrap();
    let ep = u10.pads.iter_mut().find(|p| p.number == "9").unwrap();
    assert_eq!(ep.net.as_deref(), Some("GND_PWR"));
    ep.net = Some("GND".into());
    let gates = aethelgard_eda::supply::supplies(&spec, &solved, &table, &across).unwrap();
    let g = gates.iter().find(|g| g.domain == "VDD_3V3").unwrap();
    let split = g.split.as_ref().unwrap();
    assert_eq!(
        (split.joins, split.parts.as_slice()),
        (2, &["R70".to_owned(), "U10".to_owned()][..])
    );
    let five = g
        .others
        .iter()
        .find(|o| o.what.starts_with("`VDD_5V`'s load"))
        .unwrap();
    // the plant's pad has no `GND` copper (the board draws it in the power
    // ground's fill), so the gate cannot read that join: no credit, the load
    // charged at its own worst return, the pad named
    assert!(five.charge_microvolts.is_some_and(|c| c > 0), "{five:?}");
    assert_eq!(
        (five.condition.as_deref(), five.unread.as_slice()),
        (None, &["join pad 9: Disconnected".to_owned()][..]),
        "{five:?}"
    );
}
