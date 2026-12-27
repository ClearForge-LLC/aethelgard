//! `AET-WO-5105`: every gate refuses a part it does not model, by one kind,
//! `PartNotModelled`, naming the part and the gate, before it computes
//! anything from it. Each library entry is planted with the H7's own solved
//! inputs and only the part edited, so a dropped call lands on another gate's
//! name or on the H7's facts. The CLI's gates read the specification through
//! `Specification::validate`, so they name `validate` (Amendment 1, Q5 (a)),
//! and the topology commands name themselves.

use std::path::Path;
use std::process::Command;

use aethelgard_ir::{PinTable, SolvedTopology, Specification};
use serde_json::Value;

/// The plants: a sibling family's part, another vendor's, and no part.
const PARTS: [&str; 3] = ["STM32F405RGTx", "RP2350A", "NOPE123"];
const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn example(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// What a gate answered: its kind and its words, or `ok`.
macro_rules! answer {
    ($r:expr) => {
        match $r {
            Ok(_) => ("ok".to_owned(), String::new()),
            Err(e) => (e.kind().to_owned(), e.to_string()),
        }
    };
}

/// Asserts `got` is `PartNotModelled`, naming `part` and `gate`.
#[track_caller]
fn refused(got: (String, String), part: &str, gate: &str) {
    let want =
        format!("`{part}` is not a part the {gate} gate models, so it computes nothing from it");
    assert_eq!(
        got,
        ("PartNotModelled".to_owned(), want),
        "{part} at {gate}"
    );
}

/// The H7's specification, pin table and solved topology for `base`; each
/// is edited to name a plant's part.
struct Plant {
    spec: Specification,
    table: PinTable,
    solved: SolvedTopology,
}

impl Plant {
    fn h7(base: &str) -> Self {
        let spec: Specification = serde_json::from_value(example(base)).unwrap();
        let table = aethelgard_svd_hal::pin_table("STM32H753ZITx").unwrap();
        let solved = aethelgard_ir::solve(&spec, &table, HASH).unwrap();
        Plant {
            spec,
            table,
            solved,
        }
    }
    fn spec(&self, part: &str) -> Specification {
        let mut s = self.spec.clone();
        s.mcu.part = part.into();
        s
    }
    fn table(&self, part: &str) -> PinTable {
        let mut t = self.table.clone();
        t.part = part.into();
        t
    }
    fn solved(&self, part: &str) -> SolvedTopology {
        let mut t = self.solved.clone();
        t.mcu = part.into();
        t
    }
}

/// Each library gate, each plant, on both bases: refused by name. Each
/// call's mutant (`spike/5105/mutants.py`) is killed here.
#[test]
fn every_library_gate_refuses_a_part_it_does_not_model() {
    for base in ["sentinel-01-minimal.json", "sentinel-02-bench.json"] {
        let h7 = Plant::h7(base);
        for p in PARTS {
            let (spec, solved) = (h7.spec(p), h7.solved(p));
            refused(answer!(spec.validate()), p, "validate");
            refused(
                answer!(aethelgard_ir::solve(&spec, &h7.table(p), HASH)),
                p,
                "solve",
            );
            refused(
                answer!(aethelgard_eda::schematic::emit(
                    &spec, &h7.solved, &h7.table
                )),
                p,
                "emit",
            );
            // The emitter's design, which `extract` reaches without `emit`.
            let lines = aethelgard_eda::extract::lines(&spec, &h7.solved, &h7.table).unwrap_err();
            refused((lines.kind.to_owned(), lines.message), p, "emit");
            refused(
                answer!(aethelgard_svd_hal::board::generate(
                    "plant", &solved, &h7.table
                )),
                p,
                "generate",
            );
            // The silicon rules `generate` runs after its own check.
            refused(
                answer!(aethelgard_svd_hal::board::check_silicon(&solved)),
                p,
                "generate",
            );
            // The two public entries `Plan::new` alone gates (review B1).
            refused(
                answer!(aethelgard_svd_hal::board::pin_speeds(&solved, &h7.table)),
                p,
                "generate",
            );
            refused(
                answer!(aethelgard_svd_hal::board::register_fields(
                    &solved, &h7.table
                )),
                p,
                "generate",
            );
            refused(
                answer!(aethelgard_hwdef::generate(&solved)),
                p,
                "generate hwdef",
            );
            refused(
                answer!(aethelgard_pincheck::admit(&solved, &h7.table)),
                p,
                "check pinout",
            );
            refused(
                answer!(aethelgard_pincheck::admit(&h7.solved, &h7.table(p))),
                p,
                "check pinout",
            );
            refused(
                answer!(aethelgard_twin::platform::emit(&solved)),
                p,
                "twin platform",
            );
        }
    }
}

/// The CLI: every command that reads a specification refuses at its read,
/// `Specification::validate`, so it names `validate`; the two that read a
/// topology name themselves. Exit 2, the part at `id`.
#[test]
fn every_cli_gate_refuses_a_part_it_does_not_model() {
    let dir = std::env::temp_dir().join(format!("aet-5105-gates-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let h7 = Plant::h7("sentinel-01-minimal.json");
    let out = dir.join("out");
    let out = out.to_str().unwrap();
    for p in PARTS {
        let spec = dir.join(format!("{p}.json"));
        std::fs::write(&spec, serde_json::to_vec(&h7.spec(p)).unwrap()).unwrap();
        let topology = dir.join(format!("{p}.topology.json"));
        std::fs::write(&topology, serde_json::to_vec(&h7.solved(p)).unwrap()).unwrap();
        // The topology also malformed (two nets on one pin), which its own
        // `validate` would refuse first, were the part not judged first.
        let mut broken = h7.solved(p);
        let first = broken.assignments.values().next().unwrap().pin.clone();
        broken.assignments.values_mut().nth(1).unwrap().pin = first;
        let malformed = dir.join(format!("{p}.malformed.json"));
        std::fs::write(&malformed, serde_json::to_vec(&broken).unwrap()).unwrap();
        let (s, t, m) = (
            spec.to_str().unwrap(),
            topology.to_str().unwrap(),
            malformed.to_str().unwrap(),
        );
        let cases: [(&[&str], &str); 11] = [
            (&["validate", "--file", s], "validate"),
            (&["solve", "--file", s], "validate"),
            (&["emit", "--file", s, "--out", out], "validate"),
            (&["generate", "--spec", s, "--out", out], "validate"),
            (&["check", "speeds", "--spec", s], "validate"),
            (&["verify", "--spec", s], "validate"),
            (
                &["generate", "hwdef", "--topology", t, "--out", out],
                "generate hwdef",
            ),
            (
                &["check", "pinout", "--topology", t, "--elf", s],
                "check pinout",
            ),
            (
                &["check", "pinout", "--topology", m, "--elf", s],
                "check pinout",
            ),
            (
                &["generate", "hwdef", "--topology", m, "--out", out],
                "generate hwdef",
            ),
            (&["check", "drc", "--board", s, "--spec", s], "validate"),
        ];
        for (args, gate) in cases {
            let o = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
                .args(args)
                .output()
                .unwrap();
            let line: Value = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
            let e = &line["error"];
            assert_eq!(o.status.code(), Some(2), "{args:?}: {line}");
            refused(
                (
                    e["kind"].as_str().unwrap_or("").to_owned(),
                    e["message"].as_str().unwrap_or("").to_owned(),
                ),
                p,
                gate,
            );
            assert_eq!(e["id"], p, "{args:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
