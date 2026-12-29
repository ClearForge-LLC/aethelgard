//! The fabrication-readiness gate and the board facts it rests on
//! (`AET-WO-4300k`): `readiness::check` / `conditions` / `stale` on
//! Sentinel-03 and edited copies, and the emitted board's pour, zone-connect
//! and connector-opening facts.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use aethelgard_cli::readiness;
use aethelgard_eda::stack::Stack;
use aethelgard_ir::{SolvedTopology, Specification};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn base_json() -> Value {
    serde_json::from_slice(&std::fs::read(root().join("examples/sentinel-03.json")).unwrap())
        .unwrap()
}

fn spec_of(v: &Value) -> Specification {
    serde_json::from_value(v.clone()).unwrap()
}

fn solve(spec: &Specification) -> SolvedTopology {
    let sha: String = Sha256::digest(serde_json::to_vec(spec).unwrap())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    aethelgard_ir::solve(spec, &table, &sha).unwrap()
}

/// The base specification, its solved topology and its conditions, once.
fn base() -> &'static (
    Specification,
    SolvedTopology,
    std::collections::BTreeMap<String, String>,
) {
    static B: OnceLock<(
        Specification,
        SolvedTopology,
        std::collections::BTreeMap<String, String>,
    )> = OnceLock::new();
    B.get_or_init(|| {
        let spec = spec_of(&base_json());
        let t = solve(&spec);
        let c = readiness::conditions(&spec).unwrap();
        (spec, t, c)
    })
}

/// Sentinel-03 before `AET-WO-4424` stage 2: U32 untied, and U30 and U31.B
/// unbound, with their two acknowledgements.
fn unbound_json() -> Value {
    let mut v = base_json();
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

/// [`unbound_json`], its solved topology and its readiness conditions.
fn unbound() -> &'static (
    Specification,
    SolvedTopology,
    std::collections::BTreeMap<String, String>,
) {
    static B: OnceLock<(
        Specification,
        SolvedTopology,
        std::collections::BTreeMap<String, String>,
    )> = OnceLock::new();
    B.get_or_init(|| {
        let spec = spec_of(&unbound_json());
        let t = solve(&spec);
        let c = readiness::conditions(&spec).unwrap();
        (spec, t, c)
    })
}

/// `AET-WO-4424` stage 2: Sentinel-03 as committed passes readiness. U32,
/// tied by R92, credits U30 at its tap and U31.B off it, each on the
/// condition `extract` judges on the routed board, both acknowledged: 105
/// conditions, none stale.
#[test]
fn sentinel_03_passes_readiness_with_u30_and_u31_b_credited_through_u32_s_tie() {
    let (spec, t, c) = base();
    readiness::check(spec, t, c).unwrap();
    assert_eq!(c.len(), 105);
    assert!(
        c["monitor_tap_judged:U30"].starts_with("U30: credited"),
        "{}",
        c["monitor_tap_judged:U30"]
    );
    assert!(
        c["monitor_tap_judged:U31.B"].starts_with(
            "U31.B: credited drop-bounded, not Kelvin, off U32's tap at its anchor U30"
        ),
        "{}",
        c["monitor_tap_judged:U31.B"]
    );
    assert_eq!(readiness::stale(spec, c), None);
}

/// The first gap of `edit` applied to the base, judged against the base's
/// topology and conditions (the key checks read neither).
fn gap_of(edit: impl Fn(&mut Value)) -> readiness::Gap {
    let (_, t, c) = base();
    let mut v = base_json();
    edit(&mut v);
    readiness::check(&spec_of(&v), t, c).expect_err("the edited specification must not pass")
}

fn stackup(v: &mut Value) -> &mut serde_json::Map<String, Value> {
    v["board"]["stackup"].as_object_mut().unwrap()
}

/// 76 since the power review (`AET-WO-4300k` §3): five named assumptions
/// added, the supervisor's lifecycle retired (held p. 16, active). 75 since
/// `AET-WO-4411`: U11's loss is read at its solved load, so no
/// `loss_current_gap:U11`. 96 since the module's own rail (ruled
/// 2026-11-25T21:17Z): U13's seventeen, as U11's, and four named rows,
/// U11's EN after U13's PG and U30's power-down order, Ioff buffer and
/// monitor. 102 since U31 (`AET-WO-4411` (c1), ruled 2026-11-26T04:03Z and
/// 04:51Z): U30's power-down order and Ioff buffer closed; U31's two
/// bypasses, its supply drop, partial power-down, inferred thresholds and
/// TMAX, the firmware's pulls, and U30's high-impedance load named.
/// `AET-WO-4310` (2), ruled 2026-11-27T07:42Z (3): every other gap of the
/// base is closed, and it is refused for its design alone: U30 and U31's B
/// side on `VDD_3V3_RF`. Since `AET-WO-4413` U32 drives both, but does not
/// sense at their pins (ruled 21:31Z A1 (i)), so neither is passed: 103
/// conditions (U30's `radio_rail_monitor` closed; U32's hysteresis and
/// U30's supply peak, G1, named), none stale.
#[test]
fn the_base_is_refused_only_for_the_two_parts_its_monitor_does_not_sense_with_103_conditions_none_stale()
 {
    // since `AET-WO-4424` stage 2, the base before it
    let (spec, t, c) = unbound();
    let g = readiness::check(spec, t, c).expect_err("U30 and U31.B are named");
    assert_eq!(g.id, "U30");
    assert!(
        g.message
            .contains("no package: 2 powered part(s) whose supply nothing guarantees"),
        "{}",
        g.message
    );
    for named in [
        "U30 (ESP32-C3-WROOM-02-N4) on `VDD_3V3_RF`: monitored by U32, but U32 does not sense at U30's pin; the drop between is not bounded",
        "U31.B (TXU0304PW) on `VDD_3V3_RF`: monitored by U32, but U32 does not sense at U31's pin; the drop between is not bounded",
    ] {
        assert!(g.message.contains(named), "{named}: {}", g.message);
    }
    assert!(!g.message.contains("U31.A"), "{}", g.message);
    assert_eq!(c.len(), 103);
    for id in [
        "buck_junction_screened:U10",
        "supervisor_hysteresis_typical:U12",
        "supervisor_hysteresis_typical:U32",
        "radio_supply_peak_unbounded:U30",
        "stackup_condition:outer-copper-min",
        "hse_safety_factor_unmeasured:HSE",
        "pin_capacitance_declared:U5",
        "offboard_declared:J8.2",
        "usb_pair_undeclared:PA11",
        "theta_ja_copper_mismatch:U10",
        "supervisor_delay_unstated:U12",
        "buck_junction_screened:U13",
        "control_after:U11",
        "radio_output_load:U30",
        "translator_partial_power:U31",
        "translator_threshold_inferred:U31",
        "translator_rate_inferred:U31",
        "uart_internal_pulls:U31",
    ] {
        assert!(c.contains_key(id), "{id} missing from {:?}", c.keys());
    }
    assert!(!c.contains_key("radio_rail_monitor:U30"), "{:?}", c.keys());
    assert_eq!(readiness::stale(spec, c), None);
}

/// Without U32 (U30 on its RC again, U31's OE strapped), the `4310`
/// refusal is as it was: both held by no monitor.
#[test]
fn the_base_without_its_rail_monitor_names_u30_and_u31_b_as_held_by_none() {
    let (_, t, c) = base();
    let mut v = base_json();
    v["power"].as_object_mut().unwrap().remove("rail_monitors");
    v["radio_modules"][0]["enable"] = serde_json::json!({
        "resistor": {"reference": "R90", "part": "CRCW0603_F_K", "ohms": 10000, "to": "VDD_3V3_RF"},
        "capacitor": {"reference": "C90", "part": "GRM188R71C105KA12"}});
    v["power"]["uart_crossings"][0]["controls"] =
        serde_json::json!([{"pin": "OE", "strap": "vcca", "wire": null}]);
    let g = readiness::check(&spec_of(&v), t, c).expect_err("U30 and U31.B are named");
    assert_eq!(g.id, "U30");
    for named in [
        "U30 (ESP32-C3-WROOM-02-N4) on `VDD_3V3_RF`: its supply minimum",
        "U31.B (TXU0304PW) on `VDD_3V3_RF`: its supply minimum",
    ] {
        assert!(g.message.contains(named), "{named}: {}", g.message);
    }
    assert!(g.message.contains("held by no monitor"), "{}", g.message);
}

#[test]
fn absent_fab_tolerances_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| {
        stackup(v).remove("fab_tolerances");
    });
    assert_eq!(g.id, "board.stackup.fab_tolerances");
}

#[test]
fn absent_fabricator_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| {
        let s = stackup(v);
        s.remove("fabricator");
        // Strip every bound's fabricator citation so the gate, not the
        // structure of the citations, is what refuses.
        fn strip(v: &mut Value) {
            match v {
                Value::Object(m) => {
                    if m.get("cites")
                        .is_some_and(|c| c.get("fabricator").is_some())
                    {
                        m.remove("cites");
                    }
                    m.values_mut().for_each(strip);
                }
                Value::Array(a) => a.iter_mut().for_each(strip),
                _ => {}
            }
        }
        strip(&mut v["board"]["stackup"]);
    });
    assert_eq!(g.id, "board.stackup.fabricator");
}

#[test]
fn an_empty_dc_bias_derating_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| v["power"]["conditions"]["dc_bias_derating"] = json!([]));
    assert_eq!(g.id, "power.conditions.dc_bias_derating");
}

#[test]
fn empty_loads_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| v["power"]["loads"] = json!([]));
    assert_eq!(g.id, "power.loads");
}

#[test]
fn empty_net_classes_with_power_declared_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| v["net_classes"] = json!([]));
    assert_eq!(g.id, "net_classes");
}

#[test]
fn empty_drop_limits_is_a_gap_named_for_the_key() {
    let g = gap_of(|v| v["power"]["drop_limits"] = json!([]));
    assert_eq!(g.id, "power.drop_limits");
}

#[test]
fn an_imu_with_no_orientation_is_a_hwdef_gap_naming_the_refusal() {
    let mut v = base_json();
    let mut hit = 0;
    for key in ["spi_devices", "i2c_devices"] {
        for d in v[key].as_array_mut().unwrap() {
            if d["reference"] == "U5" {
                d.as_object_mut().unwrap().remove("orientation").unwrap();
                hit += 1;
            }
        }
    }
    assert_eq!(hit, 1, "U5 must carry one orientation to remove");
    let spec = spec_of(&v);
    let c = readiness::conditions(&spec).unwrap();
    let g = readiness::check(&spec, &solve(&spec), &c).unwrap_err();
    assert_eq!(g.id, "hwdef");
    assert!(
        g.message.contains("ImuOrientationUndeclared"),
        "{}",
        g.message
    );
}

#[test]
fn a_bounded_device_above_the_reset_floor_is_a_gap_named_for_the_device() {
    let g = {
        let (_, t, c) = base();
        let mut v = base_json();
        v["mcu"].as_object_mut().unwrap().remove("reset_supervisor");
        readiness::check(&spec_of(&v), t, c).unwrap_err()
    };
    assert_eq!(g.id, "U4");
}

#[test]
fn a_missing_acknowledgement_is_a_gap_named_for_that_condition() {
    let (_, t, c) = base();
    let mut v = base_json();
    let a = v["acknowledge_conditions"].as_array_mut().unwrap();
    let at = a
        .iter()
        .position(|e| e["id"] == "buck_junction_screened:U10")
        .unwrap();
    a.remove(at);
    let g = readiness::check(&spec_of(&v), t, c).unwrap_err();
    assert_eq!(g.id, "buck_junction_screened:U10");
    assert!(g.message.contains("buck_junction_screened:U10"));
}

#[test]
fn an_acknowledgement_no_condition_produces_is_stale() {
    let (_, _, c) = base();
    let mut v = base_json();
    v["acknowledge_conditions"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "nothing:Z9", "reason": "no such condition", "condition_sha256": "0000000000000000000000000000000000000000000000000000000000000000"}));
    assert_eq!(readiness::stale(&spec_of(&v), c), Some("nothing:Z9"));
}

// ---- the emitted board ----

fn run_emit(spec: &str, out: &std::path::Path) {
    let o = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["emit", "--file", spec, "--out", out.to_str().unwrap()])
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
}

fn emitted(example: &'static str, cell: &'static OnceLock<String>) -> &'static str {
    emitted_from(example, &format!("examples/{example}.json"), cell)
}

/// The board `emit` writes for the specification at `spec`, once.
fn emitted_from(tag: &str, spec: &str, cell: &'static OnceLock<String>) -> &'static str {
    cell.get_or_init(|| {
        let dir =
            std::env::temp_dir().join(format!("aet-4300k-ready-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        run_emit(spec, &dir);
        let pcb = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().is_some_and(|x| x == "kicad_pcb"))
            .unwrap();
        std::fs::read_to_string(pcb).unwrap()
    })
}

fn board03() -> &'static str {
    static C: OnceLock<String> = OnceLock::new();
    emitted("sentinel-03", &C)
}

/// [`unbound_json`]'s board, emitted once: Sentinel-03's before
/// `AET-WO-4424` stage 2.
fn board03_unbound() -> &'static str {
    static C: OnceLock<String> = OnceLock::new();
    static SPEC: OnceLock<PathBuf> = OnceLock::new();
    let spec = SPEC.get_or_init(|| {
        let p = std::env::temp_dir().join(format!("aet-4424-unbound-{}.json", std::process::id()));
        std::fs::write(&p, serde_json::to_vec(&unbound_json()).unwrap()).unwrap();
        p
    });
    emitted_from("sentinel-03-unbound", spec.to_str().unwrap(), &C)
}

fn board01() -> &'static str {
    static C: OnceLock<String> = OnceLock::new();
    emitted("sentinel-01", &C)
}

/// `(footprint ...)` blocks of a board's text, each beginning at its header.
fn footprints(text: &str) -> Vec<&str> {
    let starts: Vec<usize> = text
        .match_indices("\n\t(footprint ")
        .map(|(i, _)| i + 1)
        .collect();
    let tail = text.find("\n\t(zone").map_or(text.len(), |i| i + 1);
    starts
        .iter()
        .enumerate()
        .map(|(k, s)| &text[*s..starts.get(k + 1).copied().unwrap_or(tail)])
        .collect()
}

fn reference(fp: &str) -> &str {
    let at = fp.find("(property \"Reference\" \"").unwrap() + "(property \"Reference\" \"".len();
    &fp[at..at + fp[at..].find('"').unwrap()]
}

fn pads(fp: &str) -> Vec<&str> {
    let starts: Vec<usize> = fp
        .match_indices("\n\t\t(pad ")
        .map(|(i, _)| i + 1)
        .collect();
    starts
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let end = starts.get(k + 1).copied().unwrap_or_else(|| {
                fp[*s..]
                    .find("\n\t\t(embedded_fonts")
                    .map_or(fp.len(), |e| s + e + 1)
            });
            &fp[*s..end]
        })
        .collect()
}

fn pad_name(pad: &str) -> &str {
    let at = pad.find('"').unwrap() + 1;
    &pad[at..at + pad[at..].find('"').unwrap()]
}

fn small_passive(fp: &str) -> bool {
    let lib = fp.split('"').nth(1).unwrap();
    (lib.starts_with("Resistor_SMD:") || lib.starts_with("Capacitor_SMD:"))
        && (lib.contains("_0402_") || lib.contains("_0603_"))
}

fn read_board(text: &str) -> aethelgard_eda::extract::ReadBoard {
    let stack = Stack::of(&base().0).unwrap();
    aethelgard_eda::extract::read(text, &stack)
        .map_err(|e| format!("{}: {}", e.kind, e.message))
        .unwrap()
}

#[test]
fn the_bucks_join_at_least_their_floor_of_copper_on_exactly_the_three_layers() {
    let read = read_board(board03());
    let pads: Vec<(String, String)> = read
        .board
        .stack
        .thermal
        .iter()
        .map(|t| (t.reference.clone(), t.pad.clone()))
        .collect();
    let joined = aethelgard_eda::pour::joined(&read.board, &read.routed, &pads);
    // `AET-WO-4411` (b), ruled 2026-11-25T21:17Z: with three bucks, each
    // keeps its screen's need on F.Cu too (U10 15 cm², U11 and U13 7 cm²).
    for (r, floor) in [("U10", 1500), ("U11", 700), ("U13", 700)] {
        let j = joined
            .iter()
            .find(|j| j.reference == r)
            .unwrap_or_else(|| panic!("{r} not joined: {joined:?}"));
        let names: Vec<&str> = j.layers.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(names, ["F.Cu", "B.Cu", "In1.Cu"], "{r}");
        for (l, a) in &j.layers {
            assert!(*a >= floor, "{r} on {l}: {a} mm2 < {floor}");
        }
    }
}

#[test]
fn smd_ground_pads_join_the_pour_solid_and_small_passives_keep_a_relief() {
    let text = board03();
    let fps = footprints(text);
    let u10 = fps.iter().find(|f| reference(f) == "U10").unwrap();
    let nine = pads(u10).into_iter().find(|p| pad_name(p) == "9").unwrap();
    assert!(nine.contains("(zone_connect 2)"), "{nine}");
    let mut small_gnd = 0;
    for fp in fps.iter().filter(|f| small_passive(f)) {
        for p in pads(fp).into_iter().filter(|p| p.contains("(net \"GND\")")) {
            small_gnd += 1;
            assert!(
                p.contains("(zone_connect 0)"),
                "{} pad {}: {p}",
                reference(fp),
                pad_name(p)
            );
        }
    }
    assert!(
        small_gnd >= 10,
        "only {small_gnd} small-passive GND pads found"
    );
}

#[test]
fn a_board_with_no_pours_joins_no_ground_pad_to_anything() {
    let text = board01();
    // Its GND zone is the plane (B.Cu); nothing is poured on the outer layer.
    assert!(
        !text.contains("\t(zone\n\t\t(net \"GND\")\n\t\t(layer \"F.Cu\")"),
        "sentinel-01 is expected to pour nothing on F.Cu"
    );
    let mut ground = 0;
    for fp in footprints(text) {
        for p in pads(fp).into_iter().filter(|p| p.contains("(net \"GND\")")) {
            ground += 1;
            assert!(
                !p.contains("zone_connect"),
                "{} pad {}: {p}",
                reference(fp),
                pad_name(p)
            );
        }
    }
    assert!(ground > 10, "only {ground} GND pads found");
}

fn judge(text: &str) -> (usize, Option<aethelgard_eda::opening::Inward>) {
    let read = read_board(text);
    aethelgard_eda::opening::judge(&read.board, |r| {
        read.footprints.get(r).map(|(_, v)| v.clone())
    })
}

/// The board `text` reads as, with part `r` turned by `f` (the courtyard is
/// already in board coordinates, so only the opening's direction changes).
fn judge_turned(
    text: &str,
    r: &str,
    f: impl Fn(u16) -> u16,
) -> Option<aethelgard_eda::opening::Inward> {
    let mut read = read_board(text);
    let part = read
        .board
        .parts
        .iter_mut()
        .find(|p| p.reference == r)
        .unwrap();
    part.rotation = f(part.rotation).rem_euclid(360);
    aethelgard_eda::opening::judge(&read.board, |x| {
        read.footprints.get(x).map(|(_, v)| v.clone())
    })
    .1
}

#[test]
fn every_connector_opens_off_the_board_on_the_emitted_sentinel_03() {
    let (n, inward) = judge(board03());
    assert_eq!(n, 8);
    assert_eq!(inward, None);
}

#[test]
fn a_connector_turned_to_face_into_the_board_is_judged_inward_and_named() {
    let text = board03();
    for rot in [270, 0] {
        let inward = judge_turned(text, "J4", |_| rot);
        assert_eq!(
            inward.map(|i| i.reference).as_deref(),
            Some("J4"),
            "J4 at {rot}"
        );
    }
    let inward = judge_turned(text, "J1", |r| r + 180);
    assert_eq!(inward.map(|i| i.reference).as_deref(), Some("J1"));
}

#[test]
fn a_zone_the_specification_does_not_declare_is_refused_as_planes_disagree() {
    let text = board03();
    let start = text
        .find("\t(zone\n\t\t(net \"GND\")\n\t\t(layer \"F.Cu\")")
        .unwrap();
    let block = &text[start..start + text[start..].find("\n\t)\n").unwrap() + 4];
    let planted = block.replace("(net \"GND\")", "(net \"VDD_3V3\")").replace(
        "075b57cb-ccd1-81fa-919f-3b444289ed74",
        "075b57cb-ccd1-81fa-919f-3b444289ed75",
    );
    assert_ne!(planted, block);
    let bad = text.replacen(
        "\t(embedded_fonts no)\n)",
        &format!("{planted}\t(embedded_fonts no)\n)"),
        1,
    );
    assert_ne!(bad, text);
    let stack = Stack::of(&base().0).unwrap();
    let e = aethelgard_eda::extract::read(&bad, &stack)
        .err()
        .expect("must refuse");
    assert_eq!(e.kind, "PlanesDisagree", "{}", e.message);
}

/// `AET-WO-4416` (2), ruled 2026-11-29T08:02Z Q2 R1: with U30 bound to U32
/// (`monitor_bound`), readiness credits U30 at its own pins and names only
/// U31's B side, which one monitor cannot also tap. The credit rests on the
/// tap `extract` judges: `--fab-out` writes a package only when every gate,
/// `extract` among them, passed on the same hashes, and Sentinel-03's
/// copper does not tap it (`supply_tier1`).
#[test]
fn a_module_bound_to_its_monitor_is_credited_and_u31_b_stays_named() {
    let (_, t, c) = unbound();
    let mut v = unbound_json();
    v["radio_modules"][0]["enable"]["monitor_bound"] = json!(true);
    let g = readiness::check(&spec_of(&v), t, c).expect_err("U31.B is named");
    assert_eq!(g.id, "U31.B");
    assert!(
        g.message
            .contains("no package: 1 powered part(s) whose supply nothing guarantees"),
        "{}",
        g.message
    );
    assert!(
        g.message.contains("U31.B (TXU0304PW) on `VDD_3V3_RF`: monitored by U32, but U32 does not sense at U31's pin"),
        "{}",
        g.message
    );
    assert!(!g.message.contains("U30 ("), "{}", g.message);
}

/// Sentinel-03 with U30 bound to U32 (`monitor_bound`): one sense branch,
/// U32.1's ground, and the stack that reads it.
fn bound_json() -> Value {
    let mut v = unbound_json();
    v["radio_modules"][0]["enable"]["monitor_bound"] = true.into();
    v
}

fn bound_stack() -> Stack {
    Stack::of(&spec_of(&bound_json())).unwrap()
}

/// [`bound_json`], written once.
fn bound_spec() -> &'static PathBuf {
    static SPEC: OnceLock<PathBuf> = OnceLock::new();
    SPEC.get_or_init(|| {
        let p = std::env::temp_dir().join(format!("aet-4423-a3-bound-{}.json", std::process::id()));
        std::fs::write(&p, serde_json::to_vec(&bound_json()).unwrap()).unwrap();
        p
    })
}

/// [`bound_json`]'s board, emitted once.
fn board03_bound() -> &'static str {
    static C: OnceLock<String> = OnceLock::new();
    emitted_from("sentinel-03-bound", bound_spec().to_str().unwrap(), &C)
}

/// The board's top-level zones that carry a `keepout`, each as its text.
fn keep_outs(text: &str) -> Vec<&str> {
    text.match_indices("\n\t(zone\n")
        .map(|(i, _)| &text[i + 1..i + 1 + text[i + 1..].find("\n\t)\n").unwrap() + 3])
        .filter(|z| z.contains("\n\t\t(keepout\n"))
        .collect()
}

/// `AET-WO-4423` A3: the bound board carries one pour keep-out, on F.Cu,
/// named for the sense pin its branch derives, and reads back; the unbound
/// board carries none.
#[test]
fn the_bound_board_carries_one_pour_keep_out_named_for_its_sense_pin_and_reads_back() {
    let text = board03_bound();
    let k = keep_outs(text);
    assert_eq!(k.len(), 1, "{k:?}");
    assert!(k[0].contains("\t\t(layer \"F.Cu\")\n"), "{}", k[0]);
    assert!(k[0].contains("\t\t(name \"sense U32.1\")\n"), "{}", k[0]);
    // it forbids copper pour and nothing else, as KiCad reads its five kinds
    assert!(
        k[0].contains(
            "\t\t(keepout\n\t\t\t(tracks allowed)\n\t\t\t(vias allowed)\n\t\t\t(pads allowed)\n\t\t\t(copperpour not_allowed)\n\t\t\t(footprints allowed)\n\t\t)\n"
        ),
        "{}",
        k[0]
    );
    aethelgard_eda::extract::read(text, &bound_stack())
        .map_err(|e| format!("{}: {}", e.kind, e.message))
        .unwrap();
    assert!(keep_outs(board03_unbound()).is_empty());
}

/// `AET-WO-4423` A3b: `check fill --expect` (and, since `AET-WO-4425`,
/// `--rows`, and since `AET-WO-4427`, `--base-rows`, which strips the
/// keep-outs itself) reads the board as `extract` does before any tool runs, so a
/// board whose keep-outs are not the ones its
/// sense branches derive is refused (exit 3), as is an expectation file that
/// states no `a3` board (the "extract refused" case `ci/test-s03-fill.sh` planted until A3b).
#[test]
fn check_fill_refuses_a_board_extract_refuses_and_a_file_with_no_a3_board() {
    let dir = std::env::temp_dir().join(format!("aet-4423-a3b-fill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = board03_bound();
    let board = dir.join("sentinel-03.kicad_pcb");
    std::fs::write(&board, text.replacen(keep_outs(text)[0], "", 1)).unwrap();
    let expect = root().join("ci/expect/s03-bound-fill.tsv");
    let no_a3 = dir.join("no-a3.tsv");
    let committed = std::fs::read_to_string(&expect).unwrap();
    std::fs::write(
        &no_a3,
        committed
            .lines()
            .filter(|l| !l.starts_with("a3\t"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
    let fill = |board: &std::path::Path, flag: &str, file: &std::path::Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
            .args(["check", "fill", "--board"])
            .arg(board)
            .arg("--spec")
            .arg(bound_spec())
            .arg(flag)
            .arg(file)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    // `AET-WO-4425` (`4424` F7): `--rows` alone reads the board as `extract`
    // does too, so the rows it writes carry the sense rows `--expect` derives,
    // and the same board is refused before any tool runs and before any row.
    let rows = dir.join("rows.tsv");
    let base = dir.join("base.tsv");
    for (flag, file) in [
        ("--expect", &expect),
        ("--rows", &rows),
        ("--base-rows", &base),
    ] {
        let (code, out) = fill(&board, flag, file);
        assert_eq!(code, Some(3), "{flag}: {out}");
        assert!(
            out.contains("the board's 0 pour keep-out(s), [], are not the 1"),
            "{flag}: {out}"
        );
    }
    for f in [&rows, &base] {
        assert!(!f.exists(), "a refused run wrote {}", f.display());
    }
    let (code, out) = fill(&board, "--expect", &no_a3);
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("states no `a3` board"), "{out}");
    // `AET-WO-4423` B, ruled (i): the flag works and `--help` does not offer it
    let help = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["check", "fill", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(
        help.contains("--rows") && help.contains("--base-rows") && !help.contains("--expect"),
        "{help}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// `AET-WO-4423` A3: the board's pour keep-outs are exactly the ones its
/// sense branches derive. One moved, missing, doubled, misnamed, forbidding
/// more, or on a board with no sense branch, is refused by name.
#[test]
fn a_pour_keep_out_moved_missing_extra_misnamed_or_widened_is_refused_by_name() {
    let text = board03_bound();
    let block = keep_outs(text)[0];
    let refused = |text: &str, stack: &Stack| {
        let e = aethelgard_eda::extract::read(text, stack)
            .err()
            .expect("must refuse");
        format!("{}: {}", e.kind, e.message)
    };
    let edit = |to: &str| {
        assert_ne!(to, block);
        text.replacen(block, to, 1)
    };
    let not_derived = "are not the 1 its sense branches derive";
    let e = refused(&edit(""), &bound_stack());
    assert!(
        e.contains("the board's 0 pour keep-out(s), [], are not the 1"),
        "{e}"
    );
    let uuid = block
        .split("(uuid \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let twin = block.replace(uuid, "00000000-0000-0000-0000-000000000001");
    let e = refused(&edit(&format!("{block}\n{twin}")), &bound_stack());
    assert!(e.contains("the board's 2 pour keep-out(s)"), "{e}");
    // every corner 0.125 mm to the right
    let moved: String = block
        .split('\n')
        .map(|l| match l.trim().strip_prefix("(xy ") {
            Some(xy) => {
                let (x, y) = xy.trim_end_matches(')').split_once(' ').unwrap();
                let um = (x.parse::<f64>().unwrap() * 1000.0).round() as i64 + 125;
                format!("\t\t\t\t(xy {}.{:03} {y})", um / 1000, um % 1000)
            }
            None => l.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let e = refused(&edit(&moved), &bound_stack());
    assert!(e.contains(not_derived), "{e}");
    let e = refused(
        &edit(&block.replace("sense U32.1", "sense U32.3")),
        &bound_stack(),
    );
    assert!(e.contains("[\"sense U32.3 on F.Cu\"]"), "{e}");
    let e = refused(
        &edit(&block.replace("(copperpour not_allowed)", "(copperpour allowed)")),
        &bound_stack(),
    );
    assert!(e.contains("forbids other than copper pour alone"), "{e}");
    let e = refused(
        &edit(&block.replace("\t\t(name \"sense U32.1\")\n", "")),
        &bound_stack(),
    );
    assert!(e.contains("names no sense branch"), "{e}");
    // the unbound board, carrying the bound board's keep-out
    let planted = board03_unbound().replacen(
        "\t(embedded_fonts no)\n)",
        &format!("{block}\n\t(embedded_fonts no)\n)"),
        1,
    );
    let stack = Stack::of(&unbound().0).unwrap();
    let e = refused(&planted, &stack);
    assert!(e.contains("are not the 0 its sense branches derive"), "{e}");
}

/// `AET-WO-4423` A3, ruled 2026-12-17T04:30Z (2): every fill zone the
/// emitter writes removes its islands (`island_removal_mode 0`), so no
/// floating copper reaches the fabrication files; read on the parsed board,
/// bound and not.
#[test]
fn every_fill_zone_the_emitter_writes_removes_its_islands() {
    for text in [board03(), board03_bound()] {
        let tree = aethelgard_eda::strict::board(text).unwrap();
        let mut fills = 0;
        for z in tree.root().all("zone") {
            if z.one("keepout").unwrap().is_some() {
                continue;
            }
            fills += 1;
            let mode = z
                .one("fill")
                .unwrap()
                .and_then(|f| f.one("island_removal_mode").unwrap())
                .and_then(|m| m.arg(1));
            assert_eq!(
                mode,
                Some("0"),
                "{}",
                z.one("layer").unwrap().unwrap().arg(1).unwrap()
            );
        }
        assert_eq!(fills, 7);
    }
}

/// Sentinel-03's board with R92's footprint (its rail monitor's tie) edited by
/// `f`, and nothing else.
fn tie_planted(f: impl Fn(&str) -> String) -> String {
    let text = board03();
    let fp = footprints(text)
        .into_iter()
        .find(|f| f.contains("(property \"Reference\" \"R92\""))
        .expect("Sentinel-03's tie R92");
    let planted = f(fp);
    assert_ne!(planted, fp);
    assert_eq!(text.matches(fp).count(), 1);
    text.replace(fp, &planted)
}

/// `AET-WO-4424` §5: the 0 Ω tie taken off the BOM but left on the board.
/// `extract`'s reader names it, with the mark, among the parts off the built
/// board, and `extract` refuses a tie so marked (`monitor_untapped`, its
/// unit test); the board as emitted fits it.
#[test]
fn a_tie_off_the_bom_but_on_the_board_is_read_as_unfitted() {
    assert!(!read_board(board03()).unfitted.contains_key("R92"));
    for mark in [
        "dnp",
        "exclude_from_bom",
        "exclude_from_pos_files",
        "board_only",
    ] {
        let read = read_board(&tie_planted(|fp| {
            assert_eq!(fp.matches("(attr smd)").count(), 1);
            fp.replace("(attr smd)", &format!("(attr smd {mark})"))
        }));
        assert_eq!(
            read.unfitted.get("R92"),
            Some(&vec![mark.to_owned()]),
            "{mark}"
        );
    }
}

/// `AET-WO-4424` §5: a net-tie footprint trying KiCad's waiver token, on the
/// tie itself. The gates' board preparation refuses it (`BoardWaiver`), and
/// `extract`'s reader does not read it; each names R92.
#[test]
fn a_tie_trying_kicad_s_net_tie_waiver_is_refused_by_name() {
    let text = tie_planted(|fp| {
        fp.replacen(
            "\t\t(attr smd)\n",
            "\t\t(attr smd)\n\t\t(net_tie_pad_groups \"1,2\")\n",
            1,
        )
    });
    let e = aethelgard_eda::board::prepare(&text, "(setup)").unwrap_err();
    assert_eq!(e.kind(), "BoardWaiver", "{e:?}");
    assert!(
        e.id()
            .is_some_and(|i| i.contains("R92") && i.contains("net_tie_pad_groups")),
        "{e:?}"
    );
    let stack = Stack::of(&base().0).unwrap();
    let r = aethelgard_eda::extract::read(&text, &stack)
        .err()
        .expect("refused");
    assert!(
        r.message.contains("footprint R92") && r.message.contains("net_tie_pad_groups"),
        "{}: {}",
        r.kind,
        r.message
    );
}

/// `AET-WO-4427` (a), ruled 2026-12-26T15:10Z: the bound board stitches the
/// ground its sense keep-out strands, each stitch joined on the `GND` plane
/// alone and the one the board derives; a board with no bound monitor has
/// none. A stitch moved, on another net, standing in the keep-out, or a via
/// joining the sense branch, is refused by name, as `extract` reads it.
#[test]
fn the_bound_board_stitches_its_stranded_ground_and_a_planted_stitch_is_refused_by_name() {
    let text = board03_bound();
    let stack = bound_stack();
    let read = aethelgard_eda::extract::read(text, &stack).unwrap();
    let stitches = aethelgard_eda::route::connectivity(&read.board, &read.routed).unwrap();
    let at: Vec<(i64, i64)> = stitches.iter().map(|v| v.at).collect();
    assert_eq!(
        stitches,
        aethelgard_eda::pour::stitches(&read.board, &read.routed, &at)
    );
    assert_eq!(at, [(81_875_000, 51_000_000)], "{stitches:?}");
    let u = aethelgard_eda::extract::read(board03_unbound(), &Stack::of(&unbound().0).unwrap())
        .unwrap();
    assert!(
        aethelgard_eda::route::connectivity(&u.board, &u.routed)
            .unwrap()
            .is_empty()
    );
    // The finder's own checks, each planted at the stitch it finds: what
    // the F.Cu pour does not see (another layer's track, a courtyard, an
    // inner via keep-out, the plane's reach) moves the stitch or leaves the
    // piece none, and no stitch is found too shallow for its via.
    {
        use aethelgard_eda::pcb::Rect;
        use aethelgard_eda::route::{InnerKeepout, Layer, Part, Segment};
        let p0 = at[0];
        let near = |d: i64| Rect {
            x0: p0.0 - d,
            y0: p0.1 - d,
            x1: p0.0 + d,
            y1: p0.1 + d,
        };
        let plant = |courtyard: Vec<((i64, i64), (i64, i64))>, inner: Vec<InnerKeepout>| Part {
            reference: "PLANT".to_owned(),
            rotation: 0,
            pads: Vec::new(),
            courtyard,
            keepouts: Vec::new(),
            inner_keepouts: inner,
        };
        let found = |b: &aethelgard_eda::route::Board, r: &aethelgard_eda::route::Routed| {
            aethelgard_eda::pour::stitches(b, r, &at)
                .iter()
                .map(|v| v.at)
                .collect::<Vec<_>>()
        };
        let plane = read
            .board
            .stack
            .planes
            .iter()
            .find(|(_, n)| n == "GND")
            .map(|(l, _)| l.clone())
            .unwrap();
        let (r, c) = (
            read.board.stack.rule("GND").via_nm / 2,
            read.board.stack.clearance_nm,
        );
        let mut track = read.routed.clone();
        track.segments.push(Segment {
            net: "PLANT".to_owned(),
            layer: Layer::B,
            start: (p0.0 - 1_000_000, p0.1),
            end: (p0.0 + 1_000_000, p0.1),
            width_nm: 200_000,
        });
        let mut yard = read.board.clone();
        let q = near(200_000);
        yard.parts.push(plant(
            vec![
                ((q.x0, q.y0), (q.x1, q.y0)),
                ((q.x1, q.y0), (q.x1, q.y1)),
                ((q.x1, q.y1), (q.x0, q.y1)),
                ((q.x0, q.y1), (q.x0, q.y0)),
            ],
            Vec::new(),
        ));
        let mut inner = read.board.clone();
        inner.parts.push(plant(
            Vec::new(),
            vec![InnerKeepout {
                layer: plane.clone(),
                rect: near(100_000),
                vias: true,
                fill: false,
            }],
        ));
        for (what, got) in [
            ("a B.Cu track", found(&read.board, &track)),
            ("a courtyard", found(&yard, &read.routed)),
            ("an inner via keep-out", found(&inner, &read.routed)),
        ] {
            assert!(!got.contains(&p0), "{what}: {got:?}");
        }
        // the plane reaches only the grid point a pitch above the stitch,
        // inside the piece but nearer its edge than the via's radius
        let s = (p0.0, p0.1 - aethelgard_eda::route::PITCH_NM);
        let mut reach = read.routed.clone();
        let z = reach
            .zones
            .iter_mut()
            .find(|z| z.net == "GND" && z.layer == plane)
            .unwrap();
        z.region = vec![Rect {
            x0: s.0 - r - c,
            y0: s.1 - r - c,
            x1: s.0 + r + c,
            y1: s.1 + r + c,
        }];
        assert_eq!(
            found(&read.board, &reach),
            [],
            "a plane that does not reach it"
        );
    }
    let refused = |text: &str| {
        let e = aethelgard_eda::extract::read(text, &stack)
            .err()
            .expect("must refuse");
        format!("{}: {}", e.kind, e.message)
    };
    let via = "\t(via\n\t\t(at 81.875 51)\n";
    assert_eq!(text.matches(via).count(), 1);
    let block_end =
        text.find(via).unwrap() + text[text.find(via).unwrap()..].find("\n\t)\n").unwrap() + 4;
    let block = &text[text.find(via).unwrap()..block_end];
    let with = |b: &str| text.replacen(block, b, 1);
    let added = |x: &str, y: &str| {
        let extra = block
            .replace("(at 81.875 51)", &format!("(at {x} {y})"))
            .replace("(uuid \"", "(uuid \"0");
        text.replacen(block, &format!("{block}{extra}"), 1)
    };
    let on_supply = block
        .replace("(net \"GND\")", "(net \"VDD_3V3\")")
        .replace("(size 0.72)", "(size 0.75)");
    for (board, want) in [
        (
            with(&block.replace("(at 81.875 51)", "(at 82 51)")),
            "NetLabelsDisagree: via (82000000, 51000000) is joined on the `GND` plane alone and is not one of the board's stitches",
        ),
        // the board's ground is split, so it has two F.Cu pours, and a stitch
        // may be on either one's net (`AET-WO-4433` (3))
        (
            with(&on_supply),
            "NetLabelsDisagree: via (81875000, 51000000) on `VDD_3V3` is joined on one layer: only a stitch of `GND` or `GND_PWR`, an F.Cu pour's net, may be",
        ),
        (
            added("81.625", "60"),
            "NetLabelsDisagree: stitch via (81625000, 60000000) stands in the pour keep-out `sense U32.1`",
        ),
        // on the branch's track: inside its keep-out, or, at a track's end,
        // the branch's own via, whose keep-out the board does not carry
        (
            added("81", "60"),
            "NetLabelsDisagree: stitch via (81000000, 60000000) stands in the pour keep-out `sense U32.1`",
        ),
        (
            added("81", "50.125"),
            "BoardUnreadable: the board's 1 pour keep-out(s), [\"sense U32.1 on F.Cu\"], are not the 2 its sense branches derive",
        ),
    ] {
        let e = refused(&board);
        assert!(e.starts_with(want), "{e}");
    }
    // `check drc` refuses the moved stitch alike, before KiCad runs: its
    // stitches cannot be judged on the fill (ruled (C), 19:00Z)
    let dir = std::env::temp_dir().join(format!("aet-4427-stitch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let drc = |name: &str, board: &str| {
        let path = dir.join(name);
        std::fs::write(&path, board).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
            .args(["check", "drc", "--board"])
            .arg(&path)
            .arg("--spec")
            .arg(bound_spec())
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    let (code, out) = drc(
        "moved.kicad_pcb",
        &with(&block.replace("(at 81.875 51)", "(at 82 51)")),
    );
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("NetLabelsDisagree") && out.contains("is not one of the board's stitches"),
        "{out}"
    );
    // a stitched board that carries a fill already is refused before KiCad
    // runs: only the fill KiCad makes in the check's own copy is credited
    let head = "\t(zone\n\t\t(net \"GND\")\n\t\t(layer \"F.Cu\")\n";
    assert_eq!(text.matches(head).count(), 1);
    let z0 = text.find(head).unwrap();
    let z1 = z0 + text[z0..].find("\n\t)\n").unwrap();
    let filled = format!(
        "{}\n\t\t(filled_polygon\n\t\t\t(layer \"F.Cu\")\n\t\t\t(pts\n\t\t\t\t(xy 80 97) (xy 81 97) (xy 81 98) (xy 80 98)\n\t\t\t)\n\t\t){}",
        &text[..z1],
        &text[z1..]
    );
    let (code, out) = drc("filled.kicad_pcb", &filled);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("BoardFilled") && out.contains("1 filled polygon(s)"),
        "{out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
