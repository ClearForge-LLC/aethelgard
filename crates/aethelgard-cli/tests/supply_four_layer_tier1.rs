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

use common::supply::{emitted, extract, gated, part, pins, s03, write};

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

/// `AET-WO-4415` e (Q-e1, ruled (b) at 2026-12-03T21:46Z): a declared power
/// ground, its tie R70 and its member U12, which the emitter does not draw
/// until stage g, passes `validate` and is refused by `emit` by name before
/// anything is drawn, never emitted with nothing designed to join the power
/// ground to `GND` (`INV-06`).
#[test]
fn a_declared_power_ground_validates_and_is_refused_by_emit_until_drawn() {
    let mut v = s024l();
    v["power"]["ground_split"] = json!({
        "net": "GND_PWR",
        "members": {"input": false, "regulators": ["U12"]},
        "tie": {"reference": "R70", "part": "CRCW0402_Z_0"},
        "source": "AET-WO-4415 e: a planted member"
    });
    let spec = write("s024l-undrawn", &v);
    let (code, out) = common::supply::run(&["validate", "--file", spec.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}");
    let dir = common::supply::scratch("s024l-undrawn-board");
    let (code, out) = common::supply::run(&[
        "emit",
        "--file",
        spec.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_ne!(code, 0, "{out}");
    assert_eq!(out["error"]["kind"], "GroundSplitUndrawn", "{out}");
    assert!(
        out["error"]["message"]
            .as_str()
            .unwrap()
            .contains("does not draw R70, U12 until AET-WO-4415 stage g"),
        "{out}"
    );
}

/// The planted power ground's specification: s024l gated at 165 mV, the block
/// with U12 its member, J9 a 1.8 V port grounded on the power ground, J10 a port
/// with a ground pin on each net.
fn s024l_split() -> Value {
    let mut v = gated(s024l(), 165);
    v["power"]["ground_split"] = json!({
        "net": "GND_PWR",
        "members": {"input": false, "regulators": ["U12"]},
        "tie": {"reference": "R70", "part": "CRCW0402_Z_0"},
        "source": "AET-WO-4415 e: a planted power ground"
    });
    let port = |reference: &str, nets: [Option<&str>; 4]| {
        let pins: Vec<Value> = (0..4)
            .map(|i| json!({"pin": (i + 1).to_string(), "net": nets[i], "offboard": null}))
            .collect();
        json!({"reference": reference, "part": "SM04B-GHS-TB", "standard": null, "pins": pins})
    };
    let connectors = v["connectors"].as_array_mut().unwrap();
    connectors.push(port("J9", [Some("VDD_1V8"), None, None, Some("GND_PWR")]));
    connectors.push(port("J10", [Some("GND"), None, None, Some("GND_PWR")]));
    v
}

/// `AET-WO-4415` e (F18, the 21:46Z ruling's planted board): the split path
/// in `supplies()`, end to end. Under ruling (b) `emit` refuses a declared
/// power ground until stage g, so this board is a fixture, not an emitted
/// board: `tests/fixtures/s024l-split.kicad_pcb`, drawn once by e2's own
/// emitter from [`s024l_split`] with that refusal bypassed for the run.
/// J9 grounds `VDD_1V8` on the power ground (`/GND_PWR`, a label until g),
/// and J10, a port with a ground pin on each net, stands for the tie. The
/// gate reads the net the block names, counts the joins on the read copper
/// (J10, and J9, whose footprint's mounting pads are on `GND`: F24), writes
/// the split, and charges `VDD_1V8`'s load per crossing under the named
/// condition, which only a pad on the power ground raises.
#[test]
fn a_planted_power_ground_is_read_from_the_copper_and_written() {
    let spec = write("s024l-split", &s024l_split());
    let board = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/s024l-split.kicad_pcb");
    let (code, v) = extract(&board, &spec);
    let s = &v["supplies"][0];
    assert_eq!(s["domain"], "VDD_3V3", "{v}");
    assert_eq!(
        s["ground_split"],
        json!({"net": "/GND_PWR", "joins": 2, "parts": ["J10", "J9"]}),
        "{v}"
    );
    let low = s["others"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["what"].as_str().unwrap().starts_with("`VDD_1V8`'s load"))
        .unwrap_or_else(|| panic!("{s}"));
    assert!(
        low["condition"]
            .as_str()
            .unwrap_or_else(|| panic!("{low}"))
            .contains("it enters on `/GND_PWR`, which joins GND at J10, J9 alone"),
        "{low}"
    );
    assert_ne!(code, 2, "{v}");
}
