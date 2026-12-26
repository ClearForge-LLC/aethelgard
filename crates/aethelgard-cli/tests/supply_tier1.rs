//! `AET-WO-1303b`: `extract`'s supply gate, through the CLI. A domain the
//! specification gives a drop limit is judged from the routed board: each
//! MCU supply and return pin's resistance bounded from the regulator, the
//! drop against the limit, every input it reads refused by name when absent,
//! and nothing about a specification without a limit moving, but a declared
//! coupled pair's `pairs` key (D2), which every specification with
//! `diff_pairs` gains.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{Value, json};

use common::supply::{
    S03, UNSPLIT, emitted, extract, gated, part, pins, root, run, s03, unsplit, write,
};

/// Sentinel-03's own drop limit (`AET-WO-4300k` D6, ruled at most 110 mV):
/// above 113 mV its supervisor's release would sit at or above the rail's
/// minimum at its pin, which `validate` refuses (`SupervisorAboveRail`).
const S03_LIMIT_MV: u32 = 110;

/// Sentinel-03's board, emitted once from its own specification, which
/// declares no drop limit. The gate's inputs can change a routing: the
/// router keeps a judged net's vias one junction region apart where the
/// gate runs (`AET-WO-1324`). Sentinel-03 gated routes byte-identical
/// (measured, FEEDBACK), so each test here judges this one board.
fn s03_board() -> &'static Path {
    static BOARD: OnceLock<PathBuf> = OnceLock::new();
    BOARD.get_or_init(|| emitted("s03", &root().join(S03)))
}

/// Sentinel-03 before `AET-WO-4424` stage 2: U32 untied, and U30 and U31.B
/// unbound, with their two acknowledgements.
fn s03_unbound() -> Value {
    let mut v = s03();
    let take = |v: &mut Value, what: &str| {
        assert!(v.as_object_mut().unwrap().remove(what).is_some(), "{what}");
    };
    take(&mut v["power"]["rail_monitors"][0], "tie");
    take(&mut v["radio_modules"][0]["enable"], "monitor_bound");
    take(
        &mut v["power"]["uart_crossings"][0]["controls"][0],
        "monitor_bound",
    );
    let acks = v["acknowledge_conditions"].as_array_mut().unwrap();
    let n = acks.len();
    acks.retain(|a| !a["id"].as_str().unwrap().starts_with("monitor_tap_judged:"));
    assert_eq!(acks.len(), n - 2);
    v
}

/// [`s03_unbound`]'s board, emitted once: main's Sentinel-03 board before
/// `AET-WO-4424` stage 2.
fn unbound_board() -> &'static Path {
    static BOARD: OnceLock<PathBuf> = OnceLock::new();
    BOARD.get_or_init(|| emitted("s03-unbound", &write("s03-unbound-spec", &s03_unbound())))
}

/// The unsplit board, emitted once.
fn unsplit_board() -> &'static Path {
    static BOARD: OnceLock<PathBuf> = OnceLock::new();
    BOARD.get_or_init(|| emitted("s03-unsplit", &root().join(UNSPLIT)))
}

/// `AET-WO-4202` (ruled (a), 21:05Z): each resistor a `power.loads` row of
/// Sentinel-03 names is the part its row describes, read from the emitted
/// copper: one pad on `VDD_3V3`, the other on the net it pulls up. The
/// emitter numbers straps and pull-ups in the order it draws them, so a part
/// leaving renumbers every later one (U2's SDO strap was R5), and a row left
/// on the old number counts another part; the supply gate refuses only a
/// sink no row names, never a row on the wrong part.
#[test]
fn each_load_row_s_resistor_is_the_part_its_row_describes() {
    // The rows' own descriptions: the I2C pull-ups (3.465 V / 2.2 kOhm, then
    // / 10 kOhm), the flash's WP and HOLD pull-ups (its pins' leakage), and
    // the 3.3 V regulator's feedback divider (3.465 V / (105 + 46.4) kOhm),
    // and the reset supervisor's NRST pull-up (`AET-WO-4300k` (9)).
    let described = [
        ("R1", "/I2C_SDA", "VDD_3V3"),
        ("R2", "/I2C_SCL", "VDD_3V3"),
        ("R3", "/EXT_SDA", "VDD_3V3"),
        ("R4", "/EXT_SCL", "VDD_3V3"),
        ("R6", "/U4_WP", "VDD_3V3"),
        ("R7", "/U4_HOLD", "VDD_3V3"),
        ("R20", "/U11_FB", "VDD_3V3"),
        ("R61", "/NRST", "VDD_3V3"),
        // `AET-WO-4411`: U30's IO2 strap pull-up (its EN pull-up R90 gone since
        // `AET-WO-4413`); U13's feedback
        // divider, and its PG's pull-up, which U11's EN follows; each on
        // the module's own rail.
        ("R91", "/U30_IO2", "VDD_3V3_RF"),
        ("R30", "/U13_FB", "VDD_3V3_RF"),
        ("R32", "/U13_PG", "VDD_3V3_RF"),
    ];
    let rows: Vec<String> = s03()["power"]["loads"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["reference"].as_str())
        .filter(|r| r.starts_with('R'))
        .map(str::to_owned)
        .collect();
    assert_eq!(rows, described.map(|(r, _, _)| r));
    let text = fs::read_to_string(s03_board()).unwrap();
    let tree = aethelgard_eda::strict::board(&text).unwrap();
    for (reference, net, rail) in described {
        let fp = tree
            .root()
            .all("footprint")
            .find(|fp| fp.field("Reference").unwrap() == Some(reference))
            .unwrap_or_else(|| panic!("{reference} is on the board"));
        let mut nets: Vec<&str> = fp
            .all("pad")
            .filter_map(|pad| pad.one("net").unwrap().and_then(|n| n.last()))
            .collect();
        nets.sort_unstable();
        let mut want = [net, rail];
        want.sort_unstable();
        assert_eq!(nets, want, "{reference}");
    }
}

/// A specification with no drop limit is not judged: no `supplies` key,
/// so its verdict's bytes are as before. Since `AET-WO-4300k` (2) a power
/// tree requires its MCU supply's limit, so that is a board with no tree
/// (sentinel-01-minimal), and Sentinel-03 without its limit is refused by
/// name before any line is judged.
#[test]
fn a_specification_without_a_drop_limit_has_no_supplies() {
    let spec = root().join("examples/sentinel-01-minimal.json");
    let board = emitted("s01-nolimit", &spec);
    let (code, v) = extract(&board, &spec);
    assert_eq!(code, 0, "{v}");
    assert!(v.get("supplies").is_none(), "{v}");
    // ...and the table says so, by the key that would turn it on
    // (`AET-WO-1609` §2).
    assert_eq!(
        part(&v, "extract.supply"),
        &json!({"gate": "extract.supply", "off": "power.drop_limits"})
    );
    let lines = v["lines"].as_array().unwrap().len() as u64;
    assert_eq!(part(&v, "extract.lines")["judged"], lines, "{v}");
    assert_eq!(part(&v, "extract.pairs")["off"], "diff_pairs");
    assert_eq!(part(&v, "extract.oscillator")["off"], "mcu.hse.crystal");
    // `AET-WO-4416` (2): no part binds a monitor, so no tap row and no taps.
    assert!(v.get("taps").is_none(), "{v}");
    assert!(
        v["ran"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["gate"] != "extract.taps"),
        "{v}"
    );
    let mut s = s03();
    s["power"]["drop_limits"] = json!([]);
    let (code, r) = extract(s03_board(), &write("s03-nolimit", &s));
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "DropLimitUndeclared", "{r}");
    assert_eq!(r["error"]["id"], "VDD_3V3", "{r}");
}

/// Every input the gate reads is refused by name when the specification
/// limits a domain and lacks it: never defaulted (`RUL-14`).
#[test]
fn each_input_the_gate_reads_is_refused_by_name_when_absent() {
    for key in [
        "outer_copper_min_um",
        "plane_copper_min_um",
        "plating_min_um",
        "copper_temperature_max_c",
    ] {
        let mut v = gated(s03(), S03_LIMIT_MV);
        v["board"]["stackup"].as_object_mut().unwrap().remove(key);
        let (code, r) = extract(s03_board(), &write(key, &v));
        assert_eq!(code, 2, "{key}: {r}");
        assert_eq!(r["error"]["kind"], "SupplyInputUndeclared", "{key}: {r}");
        assert!(
            r["error"]["message"].as_str().unwrap().contains(key),
            "{key}: {r}"
        );
    }
    // the gate's own tolerances; the via ring rule's (position, the larger
    // size, the ring) are refused at `emit`, before any board exists
    // (`via_ring_tier1`, `AET-WO-1314`)
    for key in ["hole_size_minus_um", "track_width_permille"] {
        let mut v = gated(s03(), S03_LIMIT_MV);
        v["board"]["stackup"]["fab_tolerances"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        let (code, r) = extract(s03_board(), &write(key, &v));
        assert_eq!(code, 2, "{key}: {r}");
        assert_eq!(r["error"]["kind"], "SupplyInputUndeclared", "{key}: {r}");
        assert!(
            r["error"]["message"]
                .as_str()
                .unwrap()
                .contains(&format!("fab_tolerances.{key}")),
            "{key}: {r}"
        );
    }
    // every part on the domain that draws current is named by a load
    // entry: a pull-up's removed, the gate names it
    let mut v = gated(s03(), S03_LIMIT_MV);
    v["power"]["loads"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["reference"] != "R4");
    let (code, r) = extract(s03_board(), &write("load", &v));
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "SupplySinkUncounted", "{r}");
    assert!(
        r["error"]["message"].as_str().unwrap().starts_with("R4 "),
        "{r}"
    );
    // A declared device's removed is refused before the gate, by the
    // specification's own rule (`AET-WO-4418` I2).
    let mut v = gated(s03(), S03_LIMIT_MV);
    v["power"]["loads"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["reference"] != "U4");
    let (code, r) = extract(s03_board(), &write("load", &v));
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "SupplyCurrentNotCounted", "{r}");
}

/// A limit on a domain the MCU has no pin on judges nothing, so it is
/// refused by name rather than passed. On the unsplit board: Sentinel-03's
/// one such domain is `VDD_5V`, whose regulator U10 is a member of the
/// adopted split, and `validate` refuses a limit there first
/// (`GroundSplitGateReturn`, `readiness_4300k`). Since `AET-WO-4425` (Q5),
/// `validate` names this one too, from the drawing, before any board: the
/// same kind and message as the gate, which stays as the late guard.
#[test]
fn a_limit_on_a_domain_the_load_does_not_use_is_refused() {
    let mut v = gated(unsplit(), S03_LIMIT_MV);
    // The MCU's supply keeps its limit (`DropLimitUndeclared` otherwise,
    // `AET-WO-4300k` (2)); the second names a domain with no MCU pin.
    v["power"]["drop_limits"]
        .as_array_mut()
        .unwrap()
        .push(json!({"domain": "VDD_5V", "max_millivolts": 250, "source": "test: the limit"}));
    // `gated` rewrites the stackup, so the conditions' texts move and
    // `validate` would name `ConditionAcknowledgementDrifted` first (`extract`
    // judges no acknowledgement): dropped, both judge the one defect.
    v["acknowledge_conditions"] = json!([]);
    let spec = write("five", &v);
    let (code, r) = extract(unsplit_board(), &spec);
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "SupplyTerminalMissing", "{r}");
    let (code, early) = run(&["validate", "--file", spec.to_str().unwrap()]);
    assert_eq!(code, 2, "{early}");
    for key in ["kind", "message"] {
        assert_eq!(early["error"][key], r["error"][key], "{key}: {early}");
    }
    let last = v["power"]["drop_limits"].as_array().unwrap().len() - 1;
    assert_eq!(
        early["error"]["path"],
        format!("power.drop_limits[{last}].domain"),
        "{early}"
    );
}

/// Sentinel-03 on the ring rule's vias (`AET-WO-1314`, ruling 6982875594
/// D5, inverting `1303b`'s (A)): every supply and return pin bounded, no
/// `SupplyViaPadTooSmall`, the drop within its limit.
#[test]
fn sentinel_03_on_rule_sized_vias_bounds_every_return() {
    let (_, r) = extract(s03_board(), &write("s03-ring", &gated(s03(), S03_LIMIT_MV)));
    let s = &r["supplies"][0];
    // `AET-WO-4310` (3), ruled D5 and 08:55Z: with the other domains'
    // currents in the ground copper charged, Sentinel-03 failed its limit (a
    // board question for Scotty). `AET-WO-4423` A1's ground split answers it:
    // the buck's return leaves `GND`, and the limit holds.
    assert_eq!(s["verdict"], "pass", "{s}");
    let (vdd, vss) = (pins(s, "pins"), pins(s, "returns"));
    assert_eq!((vdd.len(), vss.len()), (16, 10), "{s}");
    for p in vdd.iter().chain(&vss) {
        assert!(p["r_bound_microohms"].is_u64(), "{p}");
    }
}

/// A ring under the gate's own need: at a declared ring of 0, Sentinel-03's
/// GND vias keep the hole in the pad but not the band the gate prices, so
/// every return is refused by name with the pad that would hold it (rulings
/// 6974760231 (1), 6982875594 D5): 0.57 mm at OSH Park's tolerances since
/// `AET-WO-4300k` (b) (0.7 mm at JLCPCB's). A class
/// declaring a via under the ring rule is refused at `emit` instead
/// (`ViaRingUnheld`, `via_ring_tier1`). Since `AET-WO-4411` (c1) on
/// Sentinel-03 without U31, as it placed before: with U31 at a ring of 0 no
/// pour step keeps U10's B.Cu at its need (`BuckPourShort`, 341 of 1500
/// mm2), refused before this gate. Without U31 its lines pass only at a
/// module-rail drop limit under 27.5 mV (`LineLevelUnmet`), so the plant
/// declares 20, which the module rail's own drop exceeds: a second supply,
/// not read here. The plant is the unsplit board's (`AET-WO-4423` A1): the
/// adopted one necks `SUPPLY_RF` at U31, which the plant removes.
#[test]
fn a_via_pad_the_worst_hole_does_not_fit_refuses_its_pins_with_the_remedy() {
    let mut v = gated(unsplit(), S03_LIMIT_MV);
    // U31 removed, its line kept within U30's VIH by 4411's rail at a 20 mV
    // limit: so U13 at 4411's 105k/46.4k in its 3300 mV +/- 5 % domain, U30
    // on its RC and no U32, as `AET-WO-4413` found them.
    for r in v["power"]["regulators"].as_array_mut().unwrap() {
        if r["reference"] == "U13" {
            r["feedback"]["top"]["ohms"] = json!(105_000);
            r["feedback"]["bottom"]["ohms"] = json!(46_400);
        }
    }
    for d in v["voltage_domains"].as_array_mut().unwrap() {
        if d["id"] == "VDD_3V3_RF" {
            d["nominal_millivolts"] = json!(3300);
            d["tolerance_permille"] = json!(50);
        }
    }
    v["radio_modules"][0]["enable"] = json!({
        "resistor": {"reference": "R90", "part": "CRCW0603_F_K", "ohms": 10000, "to": "VDD_3V3_RF"},
        "capacitor": {"reference": "C90", "part": "GRM188R71C105KA12"}});
    let p = v["power"].as_object_mut().unwrap();
    p.remove("uart_crossings");
    p.remove("rail_monitors");
    for l in p["loads"].as_array_mut().unwrap() {
        if l["reference"] == "U32" {
            l["reference"] = json!("R90");
        }
    }
    p["loads"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["reference"] != "U31");
    for l in p["drop_limits"].as_array_mut().unwrap() {
        if l["domain"] == "VDD_3V3_RF" {
            l["max_millivolts"] = json!(20);
        }
    }
    v["board"]["stackup"]["fab_tolerances"]["via_ring_um"]["value"] = json!(0);
    let spec = write("s03-ring0", &v);
    let board = emitted("s03-ring0", &spec);
    let (code, r) = extract(&board, &spec);
    assert_eq!(code, 1, "{r}");
    let s = &r["supplies"][0];
    let vss = pins(s, "returns");
    assert!(!vss.is_empty());
    for p in &vss {
        assert_eq!(p["refused"]["kind"], "SupplyViaPadTooSmall", "{p}");
        assert!(
            p["refused"]["message"]
                .as_str()
                .unwrap()
                .contains("via pad >= 0.57 mm"),
            "{p}"
        );
    }
}

/// The two-layer power fixture: its supply pins bounded, its return refused
/// by name (`GroundReturnUnread`, ruling (iii)): the ground runs through a
/// zone the emitted board leaves unfilled. No drop, and a finding per pin.
///
/// `AET-WO-4410` Q12 (ruled 2026-11-24): the sense is kept off ADC1, on the
/// pin this test measured (`common::sense::keep_off_adc1`). On the PC0 sense
/// extract refuses the board, which
/// `the_two_layer_power_fixture_on_the_pc0_sense_meets_overlapping_vias` holds.
#[test]
fn the_two_layer_power_fixture_refuses_its_ground_return_by_name() {
    let spec = write(
        "s02",
        &gated(
            common::sense::keep_off_adc1(common::power::power_tree()),
            165,
        ),
    );
    let board = emitted("s02", &spec);
    let (code, v) = extract(&board, &spec);
    assert_eq!(code, 1, "{v}");
    let s = &v["supplies"][0];
    assert!(s["drop_bound_microvolts"].is_null(), "{s}");
    let vdd = pins(s, "pins");
    assert_eq!(vdd.len(), 16);
    assert!(vdd.iter().all(|p| p["r_bound_microohms"].is_u64()), "{s}");
    let vss = pins(s, "returns");
    assert!(!vss.is_empty());
    assert!(
        vss.iter()
            .all(|p| p["refused"]["kind"] == "GroundReturnUnread"),
        "{s}"
    );
    let unbounded = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["kind"] == "supply_pin_unbounded")
        .count();
    assert_eq!(unbounded, vss.len(), "{v}");
}

const PAIR: &str = "crates/aethelgard-cli/tests/fixtures/pair-standin.json";

/// D2 on the pair stand-in: each conductor of a declared pair gets the
/// line's own capacitance bound against its net's declared maximum, and the
/// mismatch is named as unverified. A conductor the extraction does not
/// bound as a line is refused by name.
#[test]
fn a_declared_pair_gets_each_conductors_bound_and_its_mismatch_named() {
    let spec = root().join(PAIR);
    let board = emitted("pair", &spec);
    let (code, v) = extract(&board, &spec);
    assert_eq!(code, 0, "{v}");
    let p = &v["pairs"][0];
    assert_eq!(p["name"], "USB_STANDIN");
    assert!(
        p["mismatch"].as_str().unwrap().starts_with("unverified:"),
        "{p}"
    );
    let conductors = p["conductors"].as_array().unwrap();
    assert_eq!(conductors.len(), 2);
    assert_eq!(
        part(&v, "extract.pairs"),
        &json!({"gate": "extract.pairs", "judged": 2})
    );
    for c in conductors {
        let line = v["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["net"] == c["net"])
            .unwrap();
        assert_eq!(c["c_bound_femtofarads"], line["c_bound_femtofarads"], "{c}");
        assert_eq!(c["declared_femtofarads"], 30_000, "{c}");
        assert_eq!(c["verdict"], "pass", "{c}");
    }
    let mut s: Value = serde_json::from_str(&fs::read_to_string(&spec).unwrap()).unwrap();
    s["diff_pairs"][0]["nets"] = json!(["SPI_SCK", "SPI_MISO"]);
    let edited = write("pair-miso", &s);
    let (code, r) = extract(&board, &edited);
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "PairConductorUnbounded", "{r}");
}

/// `AET-WO-4410` Q12, then `AET-WO-1324` (ruled 2026-11-24). With the sense
/// on PC0, the two-layer power fixture's router drew two VDD_3V3 vias whose
/// junction regions met, at (93.25, 87.125) mm and (4, 4) pitches from it,
/// and `extract` refused the board (`ViaRegionsOverlap`). The router now
/// keeps a judged net's vias one junction region apart, so the gate reads
/// the board. Every supply pin is bounded, and every return is refused by
/// its own name, `GroundReturnUnread` (the two-layer ground zone is left
/// unfilled): the refusal the PF3 layout had, recorded and not chased here.
#[test]
fn the_two_layer_power_fixture_on_the_pc0_sense_keeps_its_vias_regions_apart() {
    let spec = write("s02-pc0", &gated(common::power::power_tree(), 165));
    let board = emitted("s02-pc0", &spec);
    let (code, v) = extract(&board, &spec);
    assert_eq!(code, 1, "{v}");
    assert_eq!(v["verdict"], "fail", "{v}");
    let s = &v["supplies"][0];
    let (vdd, vss) = (pins(s, "pins"), pins(s, "returns"));
    assert_eq!((vdd.len(), vss.len()), (16, 11), "{s}");
    assert!(vdd.iter().all(|p| p["r_bound_microohms"].is_u64()), "{s}");
    assert!(
        vss.iter()
            .all(|p| p["refused"]["kind"] == "GroundReturnUnread"),
        "{s}"
    );
    // The gate stops at the returns before it prices GND, so the regions are
    // checked here too, on both judged nets (adversarial A4): each routed
    // via, array via and through-hole pad of the net on the gate's cell grid
    // holds the region `extract` gives it, and no two share a cell.
    use aethelgard_eda::{flow::Region, route, stack::Stack, supply};
    let parsed: aethelgard_ir::Specification =
        serde_json::from_str(&fs::read_to_string(&spec).unwrap()).unwrap();
    let stack = Stack::of(&parsed).unwrap();
    let rule = stack.junction.clone().unwrap();
    let tree = aethelgard_eda::strict::board(&fs::read_to_string(&board).unwrap()).unwrap();
    let (read, routed) = route::read(&tree, &stack).unwrap();
    let h = supply::PITCH_NM;
    let origin = routed
        .vias
        .first()
        .map(|v| (v.at.0.rem_euclid(h), v.at.1.rem_euclid(h)))
        .unwrap();
    for net in ["VDD_3V3", "GND"] {
        let mut holes: Vec<((i64, i64), i64)> = routed
            .vias
            .iter()
            .filter(|v| v.net == net)
            .map(|v| (v.at, read.stack.rule(net).drill_nm))
            .collect();
        for a in routed.arrays.iter().filter(|a| a.net == net) {
            holes.extend(a.at.iter().map(|&at| (at, a.drill_nm)));
        }
        for p in read.parts.iter().flat_map(|p| &p.pads) {
            if let (Some(d), Some(n)) = (p.drill_nm, p.net.as_deref())
                && n == net
            {
                let r = p.rect;
                holes.push((((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2), d));
            }
        }
        let mut owner = std::collections::BTreeMap::new();
        let mut judged = 0;
        for (k, &(at, drill)) in holes.iter().enumerate() {
            let (dx, dy) = (at.0 - origin.0, at.1 - origin.1);
            if dx.rem_euclid(h) != 0 || dy.rem_euclid(h) != 0 {
                continue;
            }
            judged += 1;
            for &(i, j) in &Region::new(h, rule.reach(drill)).cells {
                let cell = (dx / h + i, dy / h + j);
                if let Some(other) = owner.insert(cell, k) {
                    panic!("{net}: {:?} and {at:?} meet at {cell:?}", holes[other].0);
                }
            }
        }
        assert!(judged >= 20, "{net}: {judged}");
    }
}

/// `AET-WO-1324` Q1: the router's junction rule is on exactly where the
/// gate runs: on each limited domain and `GND`, at the specification's
/// tolerances and plating, so its reach is the gate's; off with no limit, or
/// with any stackup or tolerance input the gate reads undeclared
/// (adversarial A3: once on with `outer_copper_min_um` missing).
#[test]
fn the_routers_junction_rule_is_on_where_the_gate_runs() {
    use aethelgard_eda::stack::{JunctionRule, Stack};
    let spec =
        |v: &Value| -> aethelgard_ir::Specification { serde_json::from_value(v.clone()).unwrap() };
    let rule = |v: &Value| JunctionRule::of(&spec(v));
    let on = rule(&gated(s03(), S03_LIMIT_MV)).unwrap();
    // the board's stack carries it
    let stack = Stack::of(&spec(&gated(s03(), S03_LIMIT_MV))).unwrap();
    assert_eq!(stack.junction.as_ref(), Some(&on));
    assert_eq!(on.nets, ["VDD_3V3", "VDD_3V3_RF", "GND"]);
    // OSH Park's tolerances since `AET-WO-4300k` (b) (JLCPCB's were 130 and
    // 75 um).
    assert_eq!(
        (on.hole_plus_nm, on.hole_offset_nm, on.plating_nm),
        (64_000, 51_000, 18_000)
    );
    // (300000 + 64000 + 1) / 2 + 18000 + 10000 + ⌈51000·√2⌉ + 1 = 282126.
    assert_eq!(on.reach(300_000), 282_126);
    // Sentinel-03 declares its own limit since `AET-WO-4300k` D6, so the rule
    // is on for it as committed; with no limit it is off.
    assert_eq!(rule(&s03()).as_ref(), Some(&on));
    let mut v = gated(s03(), S03_LIMIT_MV);
    v["power"]["drop_limits"] = json!([]);
    assert_eq!(rule(&v), None);
    for (path, key) in [
        ("board/stackup", "plating_min_um"),
        ("board/stackup", "outer_copper_min_um"),
        ("board/stackup", "plane_copper_min_um"),
        ("board/stackup", "copper_temperature_max_c"),
        ("board/stackup/fab_tolerances", "hole_size_plus_um"),
        ("board/stackup/fab_tolerances", "hole_position_um"),
        ("board/stackup/fab_tolerances", "hole_size_minus_um"),
        ("board/stackup/fab_tolerances", "track_width_permille"),
    ] {
        let mut v = gated(s03(), 165);
        let at = format!("/{path}");
        v.pointer_mut(&at)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(key);
        assert_eq!(rule(&v), None, "{key}");
    }
}

/// `AET-WO-4416` (2), ruled 2026-11-29T08:02Z Q2 R1, planted case (d): the
/// declaration is not believed. Sentinel-03's board with U30 declared bound
/// to U32: the copper does not tap it (U32.3 sits mid-tree on
/// `VDD_3V3_RF`, U32.1 on its own via to the In1 plane, and the outer
/// layers poured), so `extract` refuses the binding by name, both sides
/// (its drop limits held since `AET-WO-4423` A1, `spike/4423/RESULTS.md`
/// M3). Without the key the report has no tap row at
/// all (`a_specification_without_a_drop_limit_has_no_supplies`). The ground
/// clause stands under `AET-WO-4423` A5: the board, emitted unbound, has no
/// sense branch, so no pour keep-out shields U32.1 from the fill. Since
/// `AET-WO-4424` stage 2 Sentinel-03 is tied and bound, so the case is
/// planted on its board before that ([`s03_unbound`]).
#[test]
fn a_binding_the_copper_does_not_tap_is_refused_by_name() {
    let mut v = s03_unbound();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(true);
    let spec = write("s03-bound", &v);
    let (code, r) = extract(unbound_board(), &spec);
    assert_eq!(code, 1, "{r}");
    let untapped: Vec<&Value> = r["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["kind"] == "monitor_untapped")
        .collect();
    assert_eq!(untapped.len(), 1, "{r}");
    let m = untapped[0]["message"].as_str().unwrap();
    assert!(
        m.starts_with("U30 binds U32 (`monitor_bound`), and the copper does not tap it at U30's pads, so its credit is refused: rail: U32.3's copper on `VDD_3V3_RF`, apart from U30.1, reaches 12 other pad(s)"),
        "{m}"
    );
    assert!(m.contains("U31.14") || m.contains("and 6 more"), "{m}");
    assert!(
        m.contains("; ground: U32.1's copper on `GND`, apart from U30.9,"),
        "{m}"
    );
    let taps = r["taps"].as_array().unwrap();
    assert_eq!(taps.len(), 1);
    assert_eq!(taps[0]["verdict"], "fail");
    assert_eq!(taps[0]["rail"]["net"], "VDD_3V3_RF");
    assert_eq!(taps[0]["ground"]["net"], "GND");
    assert_eq!(part(&r, "extract.taps")["judged"], 1);
    // `AET-WO-4423` A8, ruled 2026-12-20: with no tap, the copper bounds
    // nothing at U32.1, so the window's ground half is refused by name, never
    // zero; its rail half is bounded from L3.2 to U32.3 all the same.
    let rf = r["supplies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["domain"] == "VDD_3V3_RF")
        .unwrap();
    let w = &rf["windows"].as_array().unwrap()[..];
    assert_eq!(w.len(), 1, "{rf}");
    assert_eq!(
        (&w[0]["device"], &w[0]["monitor"]),
        (&json!("U30"), &json!("U32"))
    );
    // the rail half: U30's own 500 mA (its radio row) at the lesser of
    // U30.1's bound and U32.3's, the rest of the domain's load at U32.3's
    let (a, at_m) = (
        rf["pins"][0]["r_bound_microohms"].as_u64().unwrap(),
        w[0]["bounds_microohms"]["rail"].as_u64().unwrap(),
    );
    let rest = rf["load_milliamps"].as_u64().unwrap() - 500;
    assert_eq!(
        w[0]["rail"]["bound_microvolts"].as_u64(),
        Some((500 * a.min(at_m) + rest * at_m).div_ceil(1000)),
        "{rf}"
    );
    assert!(
        w[0]["ground"]["refused"].as_str().unwrap().starts_with(
            "U32 is not tapped at U30's ground: U32.1's copper on `GND`, apart from U30.9,"
        ),
        "{rf}"
    );
    assert_eq!(w[0]["verdict"], "fail");
    let unbounded: Vec<&str> = r["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["kind"] == "supervisor_window_unbounded")
        .map(|f| f["message"].as_str().unwrap())
        .collect();
    assert_eq!(unbounded.len(), 1, "{r}");
    assert!(
        unbounded[0].starts_with("U30 binds U32 on `VDD_3V3_RF`: the window at U32's own pins has no bound on its ground side: U32 is not tapped"),
        "{}",
        unbounded[0]
    );
    fs::remove_file(&spec).unwrap();
}
