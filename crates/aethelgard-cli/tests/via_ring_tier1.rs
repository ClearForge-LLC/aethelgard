//! `AET-WO-1314`: the via ring rule and the capacitance ladder, through the
//! CLI. Where a specification declares the fabricator's tolerances, every
//! via keeps the declared ring at the worst declared hole size and position,
//! and the board is routed at the ladder's rung with the largest smallest
//! margin on its capacitance-bounded nets; `extract` judges the result on
//! its own. A specification without them is routed as before.

#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use common::verify::{root, scratch};
use serde_json::{Value, json};

const S03: &str = "examples/sentinel-03.json";

fn run(args: &[&str]) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(args)
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    (
        out.status.code().unwrap(),
        serde_json::from_str(&stdout).unwrap(),
    )
}

fn s03() -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(S03)).unwrap()).unwrap()
}

fn write(label: &str, v: &Value) -> PathBuf {
    let path = scratch(label).join("spec.json");
    fs::write(&path, serde_json::to_string_pretty(v).unwrap()).unwrap();
    path
}

/// `emit` of `spec` into a fresh directory: its exit code, its report, and
/// the board's path when it wrote one.
fn emit(label: &str, spec: &Path) -> (i32, Value, Option<PathBuf>) {
    let dir = scratch(&format!("{label}-board"));
    let (code, v) = run(&[
        "emit",
        "--file",
        spec.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    let board = v["board"]["path"].as_str().map(PathBuf::from);
    (code, v, board)
}

/// Sentinel-03 as committed, emitted once.
fn s03_emitted() -> &'static (i32, Value, Option<PathBuf>) {
    static ONCE: OnceLock<(i32, Value, Option<PathBuf>)> = OnceLock::new();
    ONCE.get_or_init(|| emit("s03", &root().join(S03)))
}

/// `extract` of Sentinel-03's emitted board against its own specification,
/// run once: the acceptance test below and the expectation's test read it.
fn s03_extracted() -> &'static (i32, Value) {
    static ONCE: OnceLock<(i32, Value)> = OnceLock::new();
    ONCE.get_or_init(|| {
        let (code, report, board) = s03_emitted();
        assert_eq!(*code, 0, "{report}");
        let board = board.as_ref().unwrap();
        run(&["extract", "--board", board.to_str().unwrap(), "--spec", S03])
    })
}

/// `AET-WO-4430` (1) and (3), ruled 2026-12-28T20:25Z (a): Sentinel-03's
/// stitch notes as `emit` writes them, each a stranded ground piece left
/// without a stitch, pinned with the `a3` island each is.
const STITCH_NOTES: &str = "ci/expect/s03-stitch-notes.txt";

/// `AET-WO-4430`, ruled 2026-12-28T23:10Z (a): the stitch notes of
/// Sentinel-03 without `fab_tolerances` (`a_board_without_tolerances_is_routed_as_before`).
const PLAIN_STITCH_NOTES: &str = "ci/expect/s03-plain-stitch-notes.txt";

/// The pinned lines of a stitch-notes file: every line but its `#` header.
fn pinned_notes(path: &str) -> Vec<String> {
    fs::read_to_string(root().join(path))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// A report's notes, each as written.
fn notes(report: &Value) -> Vec<&str> {
    report["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap())
        .collect()
}

/// `AET-WO-4430` (1) and (3): `emit`'s output carries the finder's notes on
/// the board it wrote (`schematic::emit_moved`'s `.chain(..)`), and on
/// Sentinel-03 they are exactly the pinned ones: a change in their count,
/// kind, start or area fails here.
#[test]
fn sentinel_03_s_stitch_notes_are_the_pinned_ones() {
    let (code, report, _) = s03_emitted();
    assert_eq!(*code, 0, "{report}");
    let emitted: Vec<&str> = notes(report)
        .into_iter()
        .filter(|n| n.starts_with("Stitch"))
        .collect();
    let pinned = pinned_notes(STITCH_NOTES);
    assert_eq!(pinned.len(), 5, "{pinned:?}");
    assert_eq!(emitted, pinned);
}

/// `AET-WO-4423` A0 (`RUL-22`): the one source for what Sentinel-03 is
/// expected to do, written by hand only. CI's two s03 jobs judge their runs
/// against it (`ci/s03-expect.py`); the two tests below hold it to the board
/// and to the specification.
const EXPECT: &str = "ci/expect/sentinel-03.json";

fn expect() -> Value {
    serde_json::from_str(&fs::read_to_string(root().join(EXPECT)).unwrap()).unwrap()
}

/// A supply row as the expectation states it, projected from `extract`'s.
fn supply_row(s: &Value) -> Value {
    json!({
        "domain": s["domain"],
        "load": s["load"],
        "load_milliamps": s["load_milliamps"],
        "drop_bound_microvolts": s["drop_bound_microvolts"],
        "verdict": s["verdict"],
        "ground_split": s["ground_split"],
    })
}

/// `RUL-22`'s boundary test: `extract` on the emitted board is exactly what
/// `ci/expect/sentinel-03.json` states (its verdict, each supply's drop bound
/// in microvolts with its load, verdict and ground joins, and each finding
/// by kind and message), so the file and the board cannot drift apart
/// unnoticed. Common mode, named: this test and CI's s03 jobs run the same
/// engine and the same KiCad, so a fault that moves both alike passes this
/// equality; the check against the specification's limits below does not
/// share that mode. A mismatch is fixed by a hand edit of the file in a
/// reviewed diff: nothing writes it.
#[test]
fn sentinel_03_s_extract_is_what_its_expectation_states() {
    let (_, v) = s03_extracted();
    let e = expect();
    assert_eq!(v["verdict"], e["extract"]["verdict"], "{v}");
    assert_eq!(
        v["outline_mm"], e["extract"]["outline_mm"],
        "{EXPECT}: the outline moved"
    );
    let mut got: Vec<Value> = v["supplies"]
        .as_array()
        .unwrap()
        .iter()
        .map(supply_row)
        .collect();
    got.sort_by_key(|s| s["domain"].to_string());
    let mut want = e["extract"]["supplies"].as_array().unwrap().clone();
    want.sort_by_key(|s| s["domain"].to_string());
    assert_eq!(got, want, "{EXPECT}: the supplies moved");
    let pair = |f: &Value| (f["kind"].to_string(), f["message"].to_string());
    let mut got: Vec<_> = v["findings"].as_array().unwrap().iter().map(pair).collect();
    got.sort();
    let mut want: Vec<_> = e["extract"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(pair)
        .collect();
    want.sort();
    assert_eq!(got, want, "{EXPECT}: the findings moved");
}

/// `RUL-22`'s independent check, which reads no board: every figure the
/// expectation pins agrees with the specification's own declarations, so a
/// hand edit that states a verdict the limits do not give fails whatever the
/// board does. One row per declared drop limit and no other; each row's
/// verdict is `extract`'s rule (pass at or under the limit, in microvolts);
/// each failing row has its `supply_drop_over_limit` finding and no passing
/// one does; the outline lies inside the declared `max_outline_um`; the
/// verdict fails exactly when a finding stands; with a ground
/// split declared, each row's ground joins once, at the declared tie, and
/// without one no row states a split.
#[test]
fn sentinel_03_s_expectation_agrees_with_its_specification() {
    let (e, spec) = (expect(), s03());
    assert_eq!(e["specification"], S03);
    let limits: BTreeMap<String, u64> = spec["power"]["drop_limits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["domain"].as_str().unwrap().to_owned(),
                l["max_millivolts"].as_u64().unwrap(),
            )
        })
        .collect();
    let rows = e["extract"]["supplies"].as_array().unwrap();
    let domains: Vec<&str> = rows.iter().map(|r| r["domain"].as_str().unwrap()).collect();
    assert_eq!(
        domains
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        limits.keys().map(String::as_str).collect(),
        "one row per declared drop limit"
    );
    assert_eq!(domains.len(), limits.len(), "a domain stated twice");
    let findings = e["extract"]["findings"].as_array().unwrap();
    let split = &spec["power"]["ground_split"];
    for r in rows {
        let d = r["domain"].as_str().unwrap();
        let uv = r["drop_bound_microvolts"].as_u64().unwrap();
        let over = uv > limits[d] * 1000;
        assert_eq!(r["verdict"], if over { "fail" } else { "pass" }, "{r}");
        let named = findings.iter().any(|f| {
            f["kind"] == "supply_drop_over_limit"
                && f["message"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("`{d}`: "))
        });
        assert_eq!(named, over, "{d}: its finding");
        let joins = if split.is_null() {
            Value::Null
        } else {
            json!({"joins": 1, "net": split["net"], "parts": [split["tie"]["reference"]]})
        };
        assert_eq!(r["ground_split"], joins, "{r}");
    }
    // the outline inside the board's declared bound, in whole micrometres
    let um = |mm: &str| {
        let (whole, frac) = mm.trim().split_once('.').unwrap_or((mm.trim(), ""));
        whole.parse::<u64>().unwrap() * 1000 + format!("{frac:0<3}")[..3].parse::<u64>().unwrap()
    };
    let outline = e["extract"]["outline_mm"].as_str().unwrap();
    let (w, h) = outline.split_once(" x ").unwrap();
    let max = &spec["board"]["max_outline_um"];
    assert!(um(w) <= max["width"].as_u64().unwrap(), "{outline}");
    assert!(um(h) <= max["height"].as_u64().unwrap(), "{outline}");
    let drops = findings
        .iter()
        .filter(|f| f["kind"] == "supply_drop_over_limit")
        .count();
    assert_eq!(
        drops,
        rows.iter().filter(|r| r["verdict"] == "fail").count()
    );
    let verdict = if findings.is_empty() { "pass" } else { "fail" };
    assert_eq!(e["extract"]["verdict"], verdict);
    let failing = e["verify"]["failing_gates"].as_array().unwrap();
    assert_eq!(failing.contains(&json!("extract")), verdict == "fail");
    assert_eq!(
        e["verify"]["verdict"],
        if failing.is_empty() { "pass" } else { "fail" }
    );
    // `AET-WO-4424` stage 2: a package is written exactly when `verify`
    // passes, and it carries one credit, and `extract` one window, per part
    // the specification binds, each through the tie the specification
    // declares, its stated drop strictly under its stated margin
    assert_eq!(
        e["fab_out"]["status"] == "written",
        e["verify"]["verdict"] == "pass"
    );
    let monitor = &spec["power"]["rail_monitors"][0];
    let tie = monitor["tie"]["reference"].as_str().unwrap();
    let mut bound: Vec<String> = spec["radio_modules"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["enable"]["monitor_bound"] == true)
        .map(|m| m["reference"].as_str().unwrap().to_owned())
        .collect();
    for x in spec["power"]["uart_crossings"].as_array().unwrap() {
        if x["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["monitor_bound"] == true)
        {
            bound.push(x["reference"].as_str().unwrap().to_owned());
        }
    }
    let credits: Vec<&str> = e["fab_out"]["credits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    let windows = e["windows"].as_array().unwrap();
    assert_eq!((credits.len(), windows.len()), (bound.len(), bound.len()));
    let mv = |t: &str| -> u64 {
        let (w, f) = t.split_once('.').unwrap();
        w.parse::<u64>().unwrap() * 1000 + f.parse::<u64>().unwrap()
    };
    for ((c, w), part) in credits.iter().zip(windows).zip(&bound) {
        assert!(c.starts_with(part.as_str()), "{c}");
        assert!(
            c.contains(&format!(
                "credited drop-bounded, not Kelvin: the tie {tie} joins the rail"
            )),
            "{c}"
        );
        let margin = c
            .split(" mV of margin")
            .next()
            .unwrap()
            .rsplit(' ')
            .next()
            .unwrap();
        let drop = c
            .split(" mV against ")
            .next()
            .unwrap()
            .rsplit(' ')
            .next()
            .unwrap();
        assert!(mv(drop) < mv(margin), "{c}");
        assert_eq!(w["monitor"], monitor["reference"], "{w}");
        assert_eq!(w["leg"]["tie"], tie, "{w}");
        assert!(
            w["device"].as_str().unwrap().starts_with(part.as_str()),
            "{w}"
        );
    }
}

/// `AET-WO-4423` A1, the port pads (`spike/4423/STOP.md`, M2b), on
/// Sentinel-03's emitted board read back (the board the tests above share, no
/// second emit):
/// - each GH port's one ground pin and both its `MP` pads are on the power
///   ground, and none of its pads is on `GND`;
/// - R70, the tie, is the only part with a pad on both nets;
/// - U31 (TXU0304) has no pad on the power ground. It has one GND, so both
///   its sides, and U30 and U13 with them, stay on logic `GND`, and no
///   translator reference crosses the split (`spike/4413/survey-ground.md`
///   L282; ruled R5 (1), 2026-12-14T23:00Z: a check, not a comment).
#[test]
fn sentinel_03_s_ports_ground_on_the_power_ground_and_only_its_tie_joins_it() {
    let (code, report, board) = s03_emitted();
    assert_eq!(*code, 0, "{report}");
    let v = s03();
    let power = v["power"]["ground_split"]["net"].as_str().unwrap();
    assert_eq!(power, "GND_PWR");
    let spec: aethelgard_ir::Specification = serde_json::from_value(v.clone()).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let text = fs::read_to_string(board.as_ref().unwrap()).unwrap();
    let read = aethelgard_eda::extract::read(&text, &stack).unwrap();
    // each part's pad numbers on `net`, sorted
    let on = |reference: &str, net: &str| -> Vec<String> {
        let p = read
            .board
            .parts
            .iter()
            .find(|p| p.reference == reference)
            .unwrap_or_else(|| panic!("{reference} not on the board"));
        let mut n: Vec<String> = p
            .pads
            .iter()
            .filter(|q| q.net.as_deref() == Some(net))
            .map(|q| q.number.clone())
            .collect();
        n.sort();
        n
    };
    for (port, ground) in [("J5", "6"), ("J6", "6"), ("J7", "6"), ("J8", "4")] {
        assert_eq!(on(port, power), [ground, "MP", "MP"], "{port}");
        assert!(on(port, "GND").is_empty(), "{port}: {:?}", on(port, "GND"));
    }
    let both: Vec<&str> = read
        .board
        .parts
        .iter()
        .map(|p| p.reference.as_str())
        .filter(|r| !on(r, power).is_empty() && !on(r, "GND").is_empty())
        .collect();
    assert_eq!(both, ["R70"]);
    assert_eq!(v["power"]["ground_split"]["tie"]["reference"], "R70");
    // L282: U31 on logic `GND` alone
    assert!(on("U31", power).is_empty(), "{:?}", on("U31", power));
    assert!(!on("U31", "GND").is_empty());
}

/// Each via on a board, by (pad, drill) in mm as KiCad writes them.
fn vias(board: &Path) -> BTreeMap<(String, String), usize> {
    let text = fs::read_to_string(board).unwrap();
    let mut out = BTreeMap::new();
    for item in text.split("\n\t(via").skip(1) {
        let body = item.split("\n\t)").next().unwrap();
        let field = |key: &str| {
            let at = body.find(&format!("({key} ")).unwrap() + key.len() + 2;
            body[at..].split(')').next().unwrap().to_string()
        };
        *out.entry((field("size"), field("drill"))).or_insert(0) += 1;
    }
    out
}

/// Sentinel-03 on rule-sized vias (ruling 6982875594 D3, the acceptance):
/// every via at least the rule's pad for its drill, at OSH Park's tolerances
/// since `AET-WO-4300k` (b) (0.75 and 0.7 mm at JLCPCB's): drill + 64 um +
/// twice the 51 um position's diagonal + twice the 102 um ring, rounded up
/// to 10 um, so 0.72 mm for 0.3 and the thermal arrays' 0.67 mm for 0.254
/// (raised with a note), and the classes that declare 0.75 mm keep it; the ladder's
/// choice reported with its smallest margin; and `extract`, run on the
/// emitted board on its own, passes every capacitance-bounded net and
/// finds the same smallest margin: the ladder chose, `extract` judges.
#[test]
fn sentinel_03_on_rule_sized_vias_passes_every_bound_judged_by_extract_alone() {
    let (code, report, board) = s03_emitted();
    assert_eq!(*code, 0, "{report}");
    let board = board.as_ref().unwrap();
    let sizes = vias(board);
    assert_eq!(
        sizes.keys().cloned().collect::<Vec<_>>(),
        [
            ("0.67".to_string(), "0.254".to_string()),
            ("0.72".to_string(), "0.3".to_string()),
            ("0.75".to_string(), "0.3".to_string())
        ],
        "{sizes:?}"
    );
    let notes: Vec<&str> = report["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap())
        .collect();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("thermal vias raised from 0.554 to 0.67 mm")),
        "{notes:?}"
    );
    let ladder = &report["capacitance_ladder"];
    let margin = &ladder["smallest_margin"];
    // the fixture's golden, measured at `AET-WO-4424` stage 2 (U32 tied by
    // R92, U30 and U31.B bound; the board re-placed): rung 3, a bounded via
    // cost of 320, bounded nets not first, nearest at EXT_SCL, 71 777 fF of
    // 100 000, the pour ladder at step 1. Measured at `AET-WO-4423` A1 (the
    // ground split adopted, the board re-placed): rung 7, a bounded via cost of 320,
    // bounded nets first, nearest at EXT_SCL, 70 368 fF of 100 000, the pour
    // ladder at step 1. Measured at `AET-WO-4413` (U32 and C95 drawn, R90
    // and C90 gone): the same rung, cost and step, bounded nets first,
    // nearest at EXT_SDA, 76 862 fF of 100 000.
    // Measured at `AET-WO-4411` (c1) (U31, its UART
    // crossing, drawn; OE on VCCA): rung 7, a bounded via cost of 320,
    // bounded nets first, nearest at EXT_SDA, 84 703 fF of 100 000, the pour
    // ladder at step 1. Before (c1) (the radio module on its own regulator,
    // U13 in the module's group): rung 3, a bounded via cost of 320, bounded
    // nets not first, nearest at EXT_SCL, 89 557 fF of 100 000. Measured at `AET-WO-4300k` (OSH Park's
    // tolerances, the crystal, protection, supervisor and second input
    // ceramics drawn, J4 turned, the GND pours; the board re-placed): rung 3,
    // a bounded via cost of 320, bounded nets not first, nearest at
    // SPI_MOSI, 23 454 fF of 30 000. At `AET-WO-4410` S2 (the sense on PC0,
    // ADC1 first; the board re-placed): rung 2, a bounded via cost of 96,
    // bounded nets not first, nearest at IMU_MOSI, 27 152 fF of 30 000. At
    // `AET-WO-4300j` (the links R56-R59 drawn, the board re-placed): rung 3,
    // a bounded via cost of 320, bounded nets not first, nearest at EXT_SDA,
    // 76 135 fF. At
    // `AET-WO-4300i` (MOTOR1 on PA8 and R52-R55 drawn) it was the same rung
    // and cost, nearest at IMU_MOSI, 21 913 fF. At `AET-WO-4202` (U2
    // gone; FEEDBACK §2.3) it was the last rung (7), bounded nets first at a
    // via cost of 320, nearest at EXT_SDA, 75 697 fF. At `AET-WO-1315` it
    // was rung 5 (cost 48), nearest at I2C_SCL, 74 937 fF; at `AET-WO-1314` rung 7,
    // nearest at IMU_SCK, 24 945 fF of 30 000.
    assert_eq!(ladder["rung"], 3, "{ladder}");
    assert_eq!(ladder["bounded_via_cost"], 320, "{ladder}");
    assert_eq!(ladder["bounded_first"], false, "{ladder}");
    assert_eq!(margin["net"], "EXT_SCL", "{ladder}");
    assert_eq!(margin["c_bound_femtofarads"], 71_777, "{ladder}");
    assert_eq!(ladder["pour_step"], 1, "{ladder}");
    // `extract`, on its own: its verdict and findings are what
    // `ci/expect/sentinel-03.json` states (`AET-WO-4423` A0, judged by
    // `sentinel_03_s_extract_is_what_its_expectation_states`); every line
    // passes whatever the supplies do.
    let (_, v) = s03_extracted();
    let lines = v["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 8, "{v}");
    for l in lines {
        assert_eq!(l["verdict"], "pass", "{l}");
    }
    let imu = lines.iter().find(|l| l["net"] == "IMU_SCK").unwrap();
    assert!(
        imu["c_bound_femtofarads"].as_u64().unwrap() <= 30_000,
        "{imu}"
    );
    // the smallest margin `extract` finds is the one the ladder reported
    let smallest = lines
        .iter()
        .min_by(|a, b| {
            let m = |l: &Value| {
                let (c, d) = (
                    l["c_bound_femtofarads"].as_u64().unwrap() as i128,
                    l["declared_femtofarads"].as_u64().unwrap() as i128,
                );
                (d - c, d)
            };
            let ((x, xd), (y, yd)) = (m(a), m(b));
            (x * yd).cmp(&(y * xd))
        })
        .unwrap();
    assert_eq!(margin["net"], smallest["net"], "{ladder}");
    assert_eq!(
        margin["c_bound_femtofarads"], smallest["c_bound_femtofarads"],
        "{ladder}"
    );
}

/// A class whose declared via cannot keep the declared ring is refused by
/// name, with the pad that would (D2): never silently raised.
#[test]
fn a_class_via_under_the_ring_is_refused_by_name() {
    let mut v = s03();
    for c in v["net_classes"].as_array_mut().unwrap() {
        if c["name"] == "SUPPLY_MCU" {
            c["via"]["diameter_um"] = json!(700);
        }
    }
    let (code, r, _) = emit("unheld", &write("unheld", &v));
    assert_eq!(code, 2, "{r}");
    assert_eq!(r["error"]["kind"], "ViaRingUnheld", "{r}");
    assert_eq!(r["error"]["id"], "SUPPLY_MCU", "{r}");
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("declares a 0.7 mm via pad; the declared ring needs 0.72 mm"),
        "{r}"
    );
}

/// Each tolerance the rule needs is refused by name where the
/// specification declares `fab_tolerances` and lacks it (`RUL-14`).
#[test]
fn each_input_the_ring_rule_needs_is_refused_by_name() {
    for key in ["hole_position_um", "hole_size_plus_um", "via_ring_um"] {
        let mut v = s03();
        v["board"]["stackup"]["fab_tolerances"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        let (code, r, _) = emit(key, &write(key, &v));
        assert_eq!(code, 2, "{key}: {r}");
        assert_eq!(r["error"]["kind"], "FabToleranceUndeclared", "{key}: {r}");
        assert_eq!(
            r["error"]["id"],
            format!("board.stackup.fab_tolerances.{key}"),
            "{key}: {r}"
        );
    }
}

/// No rung fits two bounds no routing can meet: the board is refused,
/// naming each net over its bound with its figure, and nothing is written.
#[test]
fn a_board_no_rung_fits_is_refused_with_every_net_over_its_bound() {
    let mut v = s03();
    for c in v["net_constraints"].as_array_mut().unwrap() {
        if c["net_name"] == "IMU_SCK" || c["net_name"] == "IMU_MOSI" {
            c["max_capacitance_femtofarads"] = json!(12_000);
        }
    }
    let (code, r, board) = emit("over", &write("over", &v));
    assert_eq!(code, 2, "{r}");
    assert!(board.is_none(), "{r}");
    assert_eq!(r["error"]["kind"], "CapacitanceOverBound", "{r}");
    let message = r["error"]["message"].as_str().unwrap();
    for net in ["IMU_SCK", "IMU_MOSI"] {
        assert!(message.contains(&format!("`{net}` ")), "{net}: {r}");
    }
    assert!(message.contains("fF over 12000 fF"), "{r}");
}

/// A specification without `fab_tolerances` is routed as before: the
/// engine's vias and the class's declared one, no ladder, and no note but
/// the stitch finder's (`AET-WO-4430`, ruled 2026-12-28T23:10Z (a): its
/// stranded pieces left unfit, pinned exactly).
#[test]
fn a_board_without_tolerances_is_routed_as_before() {
    let mut v = s03();
    v["board"]["stackup"]
        .as_object_mut()
        .unwrap()
        .remove("fab_tolerances");
    let (code, r, board) = emit("plain", &write("plain", &v));
    assert_eq!(code, 0, "{r}");
    assert!(r.get("capacitance_ladder").is_none(), "{r}");
    let emitted = notes(&r);
    assert!(
        emitted.iter().all(|n| n.starts_with("Stitch")),
        "{emitted:?}"
    );
    let pinned = pinned_notes(PLAIN_STITCH_NOTES);
    assert_eq!(pinned.len(), 6, "{pinned:?}");
    assert_eq!(emitted, pinned);
    let sizes = vias(board.as_ref().unwrap());
    assert!(
        sizes.contains_key(&("0.6".to_string(), "0.3".to_string())),
        "{sizes:?}"
    );
    assert!(
        sizes.contains_key(&("0.554".to_string(), "0.254".to_string())),
        "{sizes:?}"
    );
}

/// A board whose lines `extract` cannot judge (the committed power fixture:
/// its translator's data pins state no maximum capacitance) is not refused
/// at `emit`: it is routed as today, the ladder records why it did not
/// choose, and `extract` refuses the board by that name on its own run.
#[test]
fn a_board_extract_cannot_judge_is_routed_as_today_and_named() {
    let spec = "crates/aethelgard-ir/tests/fixtures/sentinel-02-power.json";
    let (code, r, board) = emit("unjudged", &root().join(spec));
    assert_eq!(code, 0, "{r}");
    let ladder = &r["capacitance_ladder"];
    assert_eq!(ladder["rung"], 0, "{r}");
    assert_eq!(ladder["unjudged"]["kind"], "TranslatorPinUnbounded", "{r}");
    assert!(ladder.get("smallest_margin").is_none(), "{r}");
    // the vias are still the rule's
    let sizes = vias(board.as_ref().unwrap());
    assert!(
        sizes.keys().all(|(pad, _)| pad == "0.75" || pad == "0.7"),
        "{sizes:?}"
    );
    let (code, v) = run(&[
        "extract",
        "--board",
        board.as_ref().unwrap().to_str().unwrap(),
        "--spec",
        spec,
    ]);
    assert_eq!(code, 2, "{v}");
    assert_eq!(v["error"]["kind"], "TranslatorPinUnbounded", "{v}");
}

/// `AET-WO-1315` §1.6: every production reader of a board refuses a
/// specification whose `fab_tolerances` block lacks a field the ring rule
/// needs, as `emit` does, and never reads the board with the engine's via
/// instead (`Stack::of`). The refusal comes before any tool is looked for.
#[test]
fn every_reader_of_a_board_refuses_a_partial_tolerance_block_by_name() {
    let (code, r, board) = s03_emitted();
    assert_eq!(*code, 0, "{r}");
    let board = board.as_ref().unwrap();
    let schematic = board.with_extension("kicad_sch");
    let mut v = s03();
    v["board"]["stackup"]["fab_tolerances"]
        .as_object_mut()
        .unwrap()
        .remove("via_ring_um");
    let spec = write("partial-readers", &v);
    let (board, schematic, spec) = (
        board.to_str().unwrap(),
        schematic.to_str().unwrap(),
        spec.to_str().unwrap(),
    );
    for args in [
        vec!["check", "drc", "--board", board, "--spec", spec],
        vec![
            "check",
            "support",
            "--schematic",
            schematic,
            "--board",
            board,
            "--spec",
            spec,
        ],
        vec!["extract", "--board", board, "--spec", spec],
    ] {
        let (code, r) = run(&args);
        assert_eq!(code, 2, "{args:?}: {r}");
        assert_eq!(
            r["error"]["kind"], "FabToleranceUndeclared",
            "{args:?}: {r}"
        );
        assert_eq!(
            r["error"]["id"], "board.stackup.fab_tolerances.via_ring_um",
            "{args:?}: {r}"
        );
    }
}
